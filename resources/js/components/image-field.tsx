import { RefreshCwIcon, Trash2Icon, Undo2Icon, UploadIcon } from 'lucide-react';
import { type ComponentProps, type RefObject, useEffect, useEffectEvent, useId, useRef, useState } from 'react';

import { Button } from '@/components/ui/button';
import { CircleCropper } from '@/components/ui/circle-cropper';
import { FieldError } from '@/components/ui/field';
import { Tooltip, TooltipContent, TooltipTrigger } from '@/components/ui/tooltip';
import { type TranslationKey, useTranslation } from '@/lib/i18n';
import { imageSize, imageTypes, previewOf, refusalOf, type ShownImage, widestReduced } from '@/lib/images';
import { cn } from '@/lib/utils';
import type { ImageArea } from '@/types';

const holdsFile = ({ dataTransfer }: DragEvent) => !!dataTransfer?.types.includes('Files');

/** While the field is shown, a file dropped beside its drop zone does nothing, rather than opening in place of the page. */
function useNoDropBeside() {
    useEffect(() => {
        const refuse = (event: DragEvent) => {
            // The drop zone already took it.
            if (event.defaultPrevented || !holdsFile(event)) return;
            event.preventDefault();
            if (event.dataTransfer) event.dataTransfer.dropEffect = 'none';
        };
        window.addEventListener('dragover', refuse);
        window.addEventListener('drop', refuse);

        return () => {
            window.removeEventListener('dragover', refuse);
            window.removeEventListener('drop', refuse);
        };
    }, []);
}

/**
 * Gives `onDrop` a file dropped on `zone`, or without one, anywhere on the dialog around `field`, and tells whether one
 * is dragged over it. It listens in the DOM: in the React tree, a dialog opened from this one sits inside it, and its
 * events would come here.
 */
function useFileDrop(
    field: RefObject<HTMLElement | null>,
    zone: RefObject<HTMLElement | null> | null,
    onDrop: (file: File | undefined) => void,
) {
    const [dragging, setDragging] = useState(false);
    const drop = useEffectEvent(onDrop);
    /** Browsers also give a file for an image dragged from the page itself. */
    const isFromPage = useRef(false);

    useEffect(() => {
        const start = () => {
            isFromPage.current = true;
        };
        const end = () => {
            isFromPage.current = false;
        };
        window.addEventListener('dragstart', start);
        window.addEventListener('dragend', end);
        window.addEventListener('drop', end);

        return () => {
            window.removeEventListener('dragstart', start);
            window.removeEventListener('dragend', end);
            window.removeEventListener('drop', end);
        };
    }, []);

    useEffect(() => {
        const target = zone ? zone.current : field.current?.closest<HTMLElement>('[role="dialog"]');
        if (!target) return;

        const over = (event: DragEvent) => {
            if (!holdsFile(event) || isFromPage.current) return;
            event.preventDefault();
            event.dataTransfer!.dropEffect = 'copy';
            setDragging(true);
        };
        const leave = (event: DragEvent) => {
            // Also fires from one element of the target to the next.
            if (!target.contains(event.relatedTarget as Node | null)) setDragging(false);
        };
        const take = (event: DragEvent) => {
            if (!holdsFile(event) || isFromPage.current) return;
            event.preventDefault();
            setDragging(false);
            drop(event.dataTransfer!.files[0]);
        };
        target.addEventListener('dragover', over);
        target.addEventListener('dragleave', leave);
        target.addEventListener('drop', take);

        return () => {
            target.removeEventListener('dragover', over);
            target.removeEventListener('dragleave', leave);
            target.removeEventListener('drop', take);
        };
    }, [field, zone]);

    return dragging;
}

/**
 * The image of a form, chosen or dropped, shown before it's saved; see the Images rule in `docs/design.md`. It has no
 * visible label. The form holds the file and sends it.
 */
export function ImageField({
    file,
    saved,
    onChange,
    onRemove,
    onRestore,
    onRefuse,
    onReading,
    area,
    onAreaChange,
    error,
}: {
    /** The file chosen, which replaces `saved`. */
    file: File | null;
    /** The image already saved, unless the form removes it. */
    saved: ShownImage | null;
    /** With the file as the form shows it, until the next change. */
    onChange: (file: File, preview: ShownImage) => void;
    onRemove: () => void;
    /** Goes back to the image already saved. Given only when the form replaces or removes it: the button shows then. */
    onRestore?: () => void;
    /** With the message of a file that isn't accepted; the image stays as it was. */
    onRefuse: (error: TranslationKey) => void;
    /** Whether a chosen file is still being read: sent now, the form would lose it. */
    onReading: (reading: boolean) => void;
    /** The visible area of the image, which the user then moves and resizes over it. */
    area?: ImageArea | null;
    /** With it, the field is a square that alone takes a dropped file, rather than the dialog around it. */
    onAreaChange?: (area: ImageArea) => void;
    error?: string;
}) {
    const t = useTranslation();
    const errorId = useId();
    const field = useRef<HTMLDivElement>(null);
    const input = useRef<HTMLInputElement>(null);
    const box = useRef<HTMLButtonElement>(null);
    const frame = useRef<HTMLDivElement>(null);
    const replace = useRef<HTMLButtonElement>(null);
    /** Tells the latest file chosen from one still being read. */
    const latest = useRef(0);
    const focusNext = useRef(false);
    const [preview, setPreview] = useState<ShownImage | null>(null);
    const [filesRead, setFilesRead] = useState(0);
    const shown = file ? preview : saved;
    const hasImage = !!shown;
    const isSquare = !!onAreaChange;

    useNoDropBeside();

    useEffect(() => {
        if (preview) return () => URL.revokeObjectURL(preview.src);
    }, [preview]);

    useEffect(
        () => () => {
            latest.current = -1;
        },
        [],
    );

    // The button that had the focus is gone with the image, or with the box: the one that took its place gets it.
    useEffect(() => {
        if (focusNext.current) (hasImage ? replace : box).current?.focus();
        focusNext.current = false;
    }, [hasImage]);

    // A file can be dropped while the image is scrolled out of view.
    useEffect(() => {
        if (filesRead) field.current?.scrollIntoView({ block: 'nearest' });
    }, [filesRead]);

    const choose = async (chosen: File | undefined) => {
        if (!chosen) return;
        const turn = ++latest.current;
        onReading(true);

        const refusal = await refusalOf(chosen);
        const read = refusal ? null : await previewOf(chosen, onAreaChange && widestReduced);
        if (turn !== latest.current) {
            if (read) URL.revokeObjectURL(read.src);
            return;
        }
        // In the same render as the file or its error, so the form is never free without it.
        onReading(false);
        setFilesRead((count) => count + 1);
        if (!read) {
            onRefuse(refusal ?? 'errors.image_unreadable');
            return;
        }

        focusNext.current = !hasImage;
        setPreview(read);
        onChange(chosen, read);
    };

    const remove = () => {
        latest.current++;
        onReading(false);
        focusNext.current = true;
        setPreview(null);
        onRemove();
    };

    const restore = () => {
        latest.current++;
        onReading(false);
        // The button goes away with the focus on it. After a removal, the one that gets it isn't there yet.
        if (hasImage) replace.current?.focus();
        else focusNext.current = true;
        setPreview(null);
        onRestore?.();
    };

    const openChooser = () => input.current?.click();

    const dragging = useFileDrop(field, isSquare ? (hasImage ? frame : box) : null, choose);

    const restoreButton = onRestore && (
        <IconButton
            label={t('image.restore')}
            className={cn('shrink-0', isSquare ? 'ml-auto' : 'sm:ml-auto')}
            onClick={restore}
        >
            <Undo2Icon />
        </IconButton>
    );

    return (
        <div ref={field} role="group" aria-label={t('image.label')} className="flex flex-col gap-2">
            <input
                ref={input}
                type="file"
                accept={imageTypes}
                hidden
                onChange={(event) => {
                    void choose(event.target.files?.[0]);
                    // The same file can be chosen again.
                    event.target.value = '';
                }}
            />
            {shown ? (
                <div
                    className={cn(
                        'flex gap-3 sm:flex-col sm:items-start sm:gap-2',
                        area ? 'flex-col gap-2' : 'items-center',
                    )}
                >
                    <div className={cn('shrink-0', area ? 'w-48' : 'w-22 sm:w-32')}>
                        <div
                            ref={frame}
                            className="relative overflow-hidden rounded-md"
                            style={imageSize(shown, area ? 24 : undefined)}
                        >
                            {area && onAreaChange ? (
                                <CircleCropper key={shown.src} image={shown} area={area} onAreaChange={onAreaChange} />
                            ) : (
                                <img {...shown} alt="" draggable={false} className="size-full" />
                            )}
                            {dragging && (
                                <div className="border-foreground bg-background/80 absolute inset-0 flex flex-col items-center justify-center gap-1 rounded-md border p-1 text-center text-xs font-medium">
                                    <UploadIcon aria-hidden className="size-4" />
                                    {t('image.drop')}
                                </div>
                            )}
                        </div>
                    </div>
                    {area && <p className="text-muted-foreground text-xs">{t('image.area_help')}</p>}
                    <div className={cn('flex gap-2', area ? 'w-48' : 'sm:w-full')}>
                        <IconButton
                            ref={replace}
                            label={t('image.replace')}
                            aria-describedby={error ? errorId : undefined}
                            onClick={openChooser}
                        >
                            <RefreshCwIcon />
                        </IconButton>
                        <IconButton label={t('image.remove')} onClick={remove}>
                            <Trash2Icon />
                        </IconButton>
                        {restoreButton}
                    </div>
                </div>
            ) : (
                <div className={cn('flex gap-2', isSquare ? 'w-48 flex-col' : 'items-center sm:flex-col')}>
                    <button
                        ref={box}
                        type="button"
                        onClick={openChooser}
                        aria-describedby={error ? errorId : undefined}
                        className={cn(
                            'hover:bg-muted/50 focus-visible:border-ring focus-visible:ring-ring/50 flex w-full flex-col items-center justify-center gap-1 rounded-md border border-input border-dashed px-1 py-4 text-center text-sm outline-none focus-visible:ring-3',
                            isSquare ? 'aspect-square' : 'sm:aspect-5/7 sm:py-1 sm:text-xs',
                            error && 'border-destructive',
                            dragging && 'border-foreground bg-muted border-solid',
                        )}
                    >
                        <UploadIcon aria-hidden className="text-muted-foreground mb-1 size-4" />
                        {dragging ? (
                            <span className="font-medium">{t('image.drop')}</span>
                        ) : (
                            // By the pointer rather than the width: nothing can be dropped on a touch screen.
                            <>
                                <span className="pointer-coarse:hidden">
                                    {t.rich('image.drop_or_choose', {
                                        choose: (
                                            <span className="font-medium underline underline-offset-2">
                                                {t('image.choose_word')}
                                            </span>
                                        ),
                                    })}
                                </span>
                                <span className="hidden font-medium underline underline-offset-2 pointer-coarse:inline">
                                    {t('image.choose')}
                                </span>
                            </>
                        )}
                        <span className="text-muted-foreground text-xs">{t('image.accepted')}</span>
                    </button>
                    {restoreButton}
                </div>
            )}
            <FieldError id={errorId}>{error}</FieldError>
        </div>
    );
}

/** An icon button of the image, whose label shows in a tooltip. */
function IconButton({ label, className, ...props }: { label: string } & ComponentProps<typeof Button>) {
    return (
        <Tooltip>
            <TooltipTrigger
                render={
                    <Button
                        type="button"
                        variant="outline"
                        size="icon"
                        className={cn('size-8', className)}
                        aria-label={label}
                        {...props}
                    />
                }
            />
            <TooltipContent side="bottom">{label}</TooltipContent>
        </Tooltip>
    );
}
