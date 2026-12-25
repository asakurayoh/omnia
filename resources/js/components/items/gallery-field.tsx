import { Accessibility, type DragEndEvent, type DragOverEvent, type DragStartEvent } from '@dnd-kit/dom';
import { type Plugins } from '@dnd-kit/abstract';
import { DragDropProvider } from '@dnd-kit/react';
import { isSortable, useSortable } from '@dnd-kit/react/sortable';
import { PlusIcon, UploadIcon, XIcon } from 'lucide-react';
import { type RefObject, useEffect, useEffectEvent, useId, useRef, useState } from 'react';

import { Thumbnail } from '@/components/gallery';
import { holdsFile, useNoDropBeside } from '@/components/image-field';
import { Button } from '@/components/ui/button';
import { useEscapeCancelsDrag } from '@/hooks/use-escape-cancels-drag';
import { usePageDrag } from '@/hooks/use-page-drag';
import { type Translate, useTranslation } from '@/lib/i18n';
import { imageTypes, previewOf, refusalOf, savedImage, type ShownImage } from '@/lib/images';
import { reorder } from '@/lib/reorder';
import { type SentImage, sendImage } from '@/lib/send-image';
import { cn, describedByAll } from '@/lib/utils';
import type { SavedImage } from '@/types';

/** An image on its way to the server, or waiting for the one before it. */
type Pending = { key: string; name: string; file: File; preview: ShownImage; sent: number };

/** A file that wasn't added, by its name. */
type Refused = { key: string; name: string; error: string };

/** Gives `onDrop` the files dropped on `field`, which the main image of the form then leaves alone. */
function useDrop(field: RefObject<HTMLElement | null>, onDrop: (files: File[]) => void) {
    const [dragging, setDragging] = useState(false);
    const drop = useEffectEvent(onDrop);
    const isFromPage = usePageDrag();

    useEffect(() => {
        const element = field.current!;
        const over = (event: DragEvent) => {
            if (!holdsFile(event) || isFromPage.current) return;
            event.preventDefault();
            event.dataTransfer!.dropEffect = 'copy';
            setDragging(true);
        };
        const leave = (event: DragEvent) => {
            if (!element.contains(event.relatedTarget as Node | null)) setDragging(false);
        };
        const take = (event: DragEvent) => {
            if (!holdsFile(event) || isFromPage.current) return;
            event.preventDefault();
            setDragging(false);
            drop([...event.dataTransfer!.files]);
        };
        element.addEventListener('dragover', over);
        element.addEventListener('dragleave', leave);
        element.addEventListener('drop', take);

        return () => {
            element.removeEventListener('dragover', over);
            element.removeEventListener('dragleave', leave);
            element.removeEventListener('drop', take);
        };
    }, [field, isFromPage]);

    return dragging;
}

const thumbnailHeight = 'h-19 sm:h-21';

/**
 * The images of a gallery in a form: chosen or dropped, sent one by one as soon as they are, reordered by dragging, and
 * removed. The form only holds those that the server has, in their order, and sends their ids.
 */
export function GalleryField({
    id,
    images,
    most,
    path,
    onChange,
    onSending,
    required,
    invalid,
    describedBy,
    goneRows,
}: {
    /** Its label is `<id>-label`. */
    id: string;
    images: SavedImage[];
    /** The most images that it takes. One that already has more keeps them. */
    most: number;
    /** The address of what has the images already saved. */
    path: string;
    onChange: (images: SavedImage[]) => void;
    /** Whether an image is on its way: saved now, the form would lose it. */
    onSending: (sending: boolean) => void;
    required: boolean;
    invalid: boolean;
    /** The id of a message about it elsewhere in the form. */
    describedBy?: string;
    /** The positions of the images that the server no longer has. */
    goneRows: number[];
}) {
    const t = useTranslation();
    const descriptionId = useId();
    const field = useRef<HTMLDivElement>(null);
    const input = useRef<HTMLInputElement>(null);
    const add = useRef<HTMLButtonElement>(null);
    const [pending, setPending] = useState<Pending[]>([]);
    const [reading, setReading] = useState(0);
    const [refused, setRefused] = useState<Refused[]>([]);
    const [previews, setPreviews] = useState<Record<string, ShownImage>>({});
    const [dragged, setDragged] = useState(false);
    const isFull = images.length + pending.length >= most;

    // What the files on their way read, whatever was rendered meanwhile.
    const latest = useRef(images);
    latest.current = images;
    const waiting = useRef(0);
    const sending = useRef<Promise<void>>(Promise.resolve());
    const stop = useRef(new AbortController());
    const addresses = useRef<string[]>([]);

    useNoDropBeside();
    useEscapeCancelsDrag(dragged);
    useEffect(() => {
        const [controller, kept] = [new AbortController(), addresses.current];
        stop.current = controller;

        return () => {
            controller.abort();
            for (const address of kept.splice(0)) URL.revokeObjectURL(address);
        };
    }, []);

    const isBusy = reading > 0 || pending.length > 0;
    const tell = useEffectEvent(onSending);
    useEffect(() => tell(isBusy), [isBusy]);

    const change = (changed: SavedImage[]) => {
        latest.current = changed;
        onChange(changed);
    };

    const refuse = (name: string, error: string) =>
        setRefused((others) => [...others, { key: crypto.randomUUID(), name, error }]);

    const send = async ({ key, name, file, preview }: Pending, { signal }: AbortController) => {
        if (signal.aborted) return;
        const answer: SentImage = await sendImage(
            file,
            (sent) => setPending((all) => all.map((one) => (one.key === key ? { ...one, sent } : one))),
            signal,
        );

        waiting.current--;
        setPending((all) => all.filter((one) => one.key !== key));
        if ('image' in answer) {
            setPreviews((all) => ({ ...all, [answer.image.id]: preview }));
            change([...latest.current, answer.image]);
        } else {
            refuse(name, answer.error);
        }
    };

    /** Reads each file as soon as it's chosen, and sends them one after the other, in their order. */
    const take = async (files: File[]) => {
        if (files.length === 0) return;
        const controller = stop.current;
        setRefused([]);
        setReading((count) => count + 1);
        onSending(true);

        for (const file of files) {
            const refusal =
                (await refusalOf(file)) ??
                (latest.current.length + waiting.current >= most
                    ? `errors.gallery_full_${most === 1 ? 'one' : 'other'}?count=${most}`
                    : null);
            if (refusal === null) waiting.current++;
            const preview = refusal === null ? await previewOf(file) : null;
            if (controller.signal.aborted) {
                if (preview) URL.revokeObjectURL(preview.src);
                return;
            }
            if (!preview) {
                if (refusal === null) waiting.current--;
                refuse(file.name, refusal ?? 'errors.image_unreadable');
                continue;
            }

            addresses.current.push(preview.src);
            const next: Pending = { key: crypto.randomUUID(), name: file.name, file, preview, sent: 0 };
            setPending((all) => [...all, next]);
            sending.current = sending.current.then(() => send(next, controller));
        }
        setReading((count) => count - 1);
    };

    const remove = (image: SavedImage) => {
        const position = images.findIndex(({ id }) => id === image.id);
        change(latest.current.filter(({ id }) => id !== image.id));
        setRefused([]);
        // The cross goes away with the focus on it: the next one gets it, or the one before, or the tile that adds.
        requestAnimationFrame(() => {
            const crosses = field.current?.querySelectorAll<HTMLElement>('[data-remove]') ?? [];
            (crosses[Math.min(position, crosses.length - 1)] ?? add.current)?.focus();
        });
    };

    const dragging = useDrop(field, (files) => void take(files));
    const describe = useRef(t);
    describe.current = t;
    const [plugins] = useState(() => announcements(describe));

    return (
        <div
            ref={field}
            id={id}
            role="group"
            aria-labelledby={`${id}-label`}
            aria-describedby={describedByAll(descriptionId, describedBy)}
            className="flex min-w-0 flex-col gap-2"
        >
            <input
                ref={input}
                type="file"
                accept={imageTypes}
                multiple
                hidden
                onChange={(event) => {
                    void take([...(event.target.files ?? [])]);
                    // The same files can be chosen again.
                    event.target.value = '';
                }}
            />
            <DragDropProvider
                plugins={plugins}
                onDragStart={() => setDragged(true)}
                onDragEnd={(event) => {
                    setDragged(false);
                    if (!event.canceled) change(reorder(latest.current, ({ id }) => id, event));
                }}
            >
                <ul
                    className={cn(
                        'flex flex-wrap gap-2 rounded-md',
                        dragging && 'outline-foreground outline-2 outline-offset-4',
                    )}
                >
                    {images.map((image, index) => (
                        <Tile
                            key={image.id}
                            id={image.id}
                            image={previews[image.id] ?? savedImage(path, image)}
                            index={index}
                            count={images.length}
                            gone={goneRows.includes(index)}
                            onRemove={() => remove(image)}
                        />
                    ))}
                    {pending.map(({ key, name, preview, sent }) => (
                        <li key={key} className={cn('relative max-w-full shrink-0', thumbnailHeight)}>
                            <div className="h-full opacity-40">
                                <Thumbnail image={preview} height={84} alt="" />
                            </div>
                            <div
                                role="progressbar"
                                aria-label={t('gallery.sending', { name })}
                                aria-valuemin={0}
                                aria-valuemax={100}
                                aria-valuenow={Math.round(sent * 100)}
                                className="bg-background absolute inset-x-1.5 bottom-1.5 h-1.5 overflow-hidden rounded-full border"
                            >
                                <div
                                    className="bg-primary h-full transition-[width]"
                                    style={{ width: `${sent * 100}%` }}
                                />
                            </div>
                        </li>
                    ))}
                    {!isFull && (
                        <li className={cn('shrink-0', thumbnailHeight)}>
                            <button
                                ref={add}
                                type="button"
                                onClick={() => input.current?.click()}
                                aria-label={t('gallery.add_images')}
                                className={cn(
                                    'hover:bg-muted/50 border-input text-muted-foreground focus-visible:border-ring focus-visible:ring-ring/50 flex aspect-square h-full flex-col items-center justify-center gap-1 rounded-md border border-dashed text-sm outline-none focus-visible:ring-3',
                                    invalid && 'border-destructive',
                                )}
                            >
                                {dragging ? (
                                    <UploadIcon aria-hidden className="size-4" />
                                ) : (
                                    <PlusIcon aria-hidden className="size-4" />
                                )}
                                {t(dragging ? 'gallery.drop' : 'common.add')}
                            </button>
                        </li>
                    )}
                </ul>
            </DragDropProvider>
            <p id={descriptionId} className="text-muted-foreground text-xs">
                {required && <span className="sr-only">{t('common.required')}. </span>}
                {/* By the pointer rather than the width: nothing can be dropped on a touch screen. */}
                <span className="pointer-coarse:hidden">
                    {t(images.length > 1 ? 'gallery.hint' : 'gallery.hint_drop')}
                </span>
                {images.length > 1 && <span className="hidden pointer-coarse:inline">{t('gallery.hint_touch')}</span>}
            </p>
            {refused.length > 0 && (
                <ul role="alert" className="text-destructive flex flex-col gap-1 text-sm">
                    {refused.map(({ key, name, error }) => (
                        <li key={key} className="wrap-anywhere">
                            {t('gallery.refused', { name, reason: t.message(error) ?? '' })}
                        </li>
                    ))}
                </ul>
            )}
        </div>
    );
}

/** A saved image: it's dragged by its picture, at once with a mouse and after a long press on a touch screen. */
function Tile({
    id,
    image,
    index,
    count,
    gone,
    onRemove,
}: {
    id: string;
    image: ShownImage;
    index: number;
    count: number;
    gone: boolean;
    onRemove: () => void;
}) {
    const t = useTranslation();
    const { ref, handleRef, isDragging } = useSortable({ id, index, disabled: count < 2 });
    const position = { position: index + 1, count };

    return (
        <li ref={ref} className={cn('relative max-w-full shrink-0', thumbnailHeight, isDragging && 'z-10 shadow-lg')}>
            <button
                ref={handleRef}
                type="button"
                disabled={count < 2}
                aria-label={t('gallery.move', position)}
                // A long press would otherwise open the menu of the image.
                onContextMenu={(event) => event.preventDefault()}
                className={cn(
                    'focus-visible:ring-ring/50 block h-full max-w-full rounded-md outline-none select-none [-webkit-touch-callout:none] focus-visible:ring-[3px]',
                    count > 1 && 'cursor-grab active:cursor-grabbing',
                    gone && 'ring-destructive ring-2',
                )}
            >
                <Thumbnail image={image} height={84} alt={t('gallery.image', position)} />
            </button>
            <Button
                type="button"
                variant="outline"
                size="icon"
                data-remove
                aria-label={t('gallery.remove', position)}
                onClick={onRemove}
                className="bg-background dark:bg-background absolute top-1 right-1 size-5.5 rounded-sm border-0 pointer-coarse:after:absolute pointer-coarse:after:-inset-2"
            >
                <XIcon className="size-3.5" />
            </Button>
        </li>
    );
}

/** What dnd-kit tells screen readers, by the positions of the images, in the page's language. */
function announcements(t: { current: Translate }) {
    const positionOf = ({ operation: { source } }: DragStartEvent | DragEndEvent) =>
        isSortable(source) ? { from: source.initialIndex + 1, to: source.index + 1 } : null;

    return (defaults: Plugins) => [
        ...defaults,
        Accessibility.configure({
            screenReaderInstructions: { draggable: t.current('gallery.instructions') },
            announcements: {
                dragstart: (event: DragStartEvent) => {
                    const position = positionOf(event);

                    return position ? t.current('gallery.picked_up', { position: position.from }) : undefined;
                },
                // Told before the image moves: it takes the place of the one it's over.
                dragover: ({ operation: { source, target } }: DragOverEvent) =>
                    isSortable(target) && target.id !== source?.id
                        ? t.current('gallery.moved', { position: target.index + 1 })
                        : undefined,
                dragend: (event: DragEndEvent) => {
                    const position = positionOf(event);
                    if (!position) return undefined;

                    return event.canceled
                        ? t.current('gallery.canceled', { position: position.from })
                        : t.current('gallery.dropped', { position: position.to });
                },
            },
        }),
    ];
}
