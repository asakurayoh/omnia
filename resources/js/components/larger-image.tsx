import * as DialogPrimitive from '@ui-sdk/react/dialog';
import { ChevronLeftIcon, ChevronRightIcon, XIcon } from 'lucide-react';
import { type CSSProperties, type ReactNode, useEffect, useLayoutEffect, useRef, useState } from 'react';

import { DialogOverlay } from '@/components/ui/dialog';
import { useRetained } from '@/hooks/use-retained';
import { useTranslation } from '@/lib/i18n';
import { imageAttributes, type ShownImage } from '@/lib/images';
import { swipeStep } from '@/lib/swipes';
import { bodyContainer, cn } from '@/lib/utils';

/** An image that can open larger, as the page shows it, with what goes under it. */
export type LargerImage = {
    image: ShownImage;
    /** The title of its item or its entity. */
    title: string;
    /** Its place in its gallery, like “Photos · 2 of 10”. */
    place?: string;
};

/** What opens an image larger: the button that did it gets the focus back. */
export type OpenLarger = (image: ShownImage, button: HTMLElement) => void;

/** `images`, which open larger over the page and lead to each other: `open` opens one, in `dialog`, to render once. */
export function useLargerImages(images: LargerImage[]): { open: OpenLarger; dialog: ReactNode } {
    /** By its address, since the images of the page can change meanwhile. */
    const [opened, setOpened] = useState<{ src: string; button: HTMLElement } | null>(null);
    const index = images.findIndex(({ image }) => image.src === opened?.src);
    const button = useRetained(opened)?.button;

    return {
        open: ({ src }, button) => setOpened({ src, button }),
        dialog: button && (
            <LargerImageDialog
                shown={images[index] ?? null}
                previous={images[index - 1]}
                next={index === -1 ? undefined : images[index + 1]}
                onShow={({ image }) => setOpened({ src: image.src, button })}
                onClose={() => setOpened(null)}
                button={button}
            />
        ),
    };
}

/** A button around an image, as large as it, that opens it larger. */
export function LargerImageButton({
    image,
    label,
    onOpen,
    className,
    style,
    children,
}: {
    image: ShownImage;
    label: string;
    onOpen: OpenLarger;
    className?: string;
    style?: CSSProperties;
    children: ReactNode;
}) {
    return (
        <button
            type="button"
            aria-label={label}
            onClick={({ currentTarget }) => onOpen(image, currentTarget)}
            style={style}
            className={cn(
                'focus-visible:ring-ring/50 block cursor-zoom-in rounded-md outline-none focus-visible:ring-[3px]',
                className,
            )}
        >
            {children}
        </button>
    );
}

const roundButton =
    'flex size-10 items-center justify-center rounded-full bg-white/15 text-white outline-none hover:bg-white/25 focus-visible:ring-[3px] focus-visible:ring-white/60 [&_svg]:size-5';

function LargerImageDialog({
    shown,
    previous,
    next,
    onShow,
    onClose,
    button,
}: {
    shown: LargerImage | null;
    previous?: LargerImage;
    next?: LargerImage;
    onShow: (image: LargerImage) => void;
    onClose: () => void;
    button: HTMLElement;
}) {
    const t = useTranslation();
    const content = useRef<HTMLDivElement>(null);
    const touched = useRef<{ x: number; y: number } | null>(null);
    const visible = useRetained(shown);
    const src = shown?.image.src;

    // The arrow that had the focus is gone at each end: the keys would no longer reach the dialog.
    useLayoutEffect(() => {
        if (src && document.activeElement === document.body) content.current?.focus({ preventScroll: true });
    }, [src]);

    const step = (by: -1 | 0 | 1) => {
        const other = by === -1 ? previous : by === 1 ? next : undefined;
        if (other) onShow(other);
    };

    return (
        <DialogPrimitive.Dialog
            open={!!shown}
            onOpenChange={(open) => !open && onClose()}
            // Out of the text and the list around the image.
            container={bodyContainer()}
        >
            <DialogOverlay className="bg-black/80 backdrop-blur-md" />
            <DialogPrimitive.DialogContent
                ref={content}
                initialFocus="content"
                finalFocus={() => button}
                onKeyDown={({ key, altKey, ctrlKey, metaKey, shiftKey }) => {
                    if (altKey || ctrlKey || metaKey || shiftKey) return;
                    step(key === 'ArrowLeft' ? -1 : key === 'ArrowRight' ? 1 : 0);
                }}
                onTouchStart={({ touches }) => {
                    // Two fingers zoom, and one then moves over the zoomed page.
                    const zooming = touches.length > 1 || (window.visualViewport?.scale ?? 1) > 1;
                    touched.current = zooming ? null : { x: touches[0].clientX, y: touches[0].clientY };
                }}
                onTouchEnd={({ changedTouches }) => {
                    const { clientX: x, clientY: y } = changedTouches[0];
                    if (touched.current) step(swipeStep(touched.current, { x, y }));
                    touched.current = null;
                }}
                onClick={({ target }) => {
                    if (target instanceof Element && !target.closest('img, button')) onClose();
                }}
                className="data-open:animate-in data-closed:animate-out data-closed:fill-mode-forwards data-closed:fade-out-0 data-open:fade-in-0 fixed inset-0 z-50 m-0 flex h-dvh max-h-none w-full max-w-none touch-pan-y touch-pinch-zoom flex-col items-center justify-center gap-4 overflow-y-auto border-0 bg-transparent pt-16 pb-4 text-white duration-200 outline-none md:px-20"
            >
                {visible && (
                    <>
                        <DialogPrimitive.DialogClose
                            aria-label={t('common.close')}
                            className={cn(roundButton, 'absolute top-4 right-4 md:right-6')}
                        >
                            <XIcon aria-hidden />
                        </DialogPrimitive.DialogClose>
                        <Picture key={visible.image.src} {...visible} />
                        <div className="grid w-full shrink-0 grid-cols-[2.5rem_minmax(0,1fr)_2.5rem] items-center gap-3 px-4 md:block md:w-auto">
                            {previous && (
                                <button
                                    type="button"
                                    aria-label={t('larger_image.previous')}
                                    onClick={() => step(-1)}
                                    className={cn(roundButton, 'md:absolute md:top-1/2 md:left-6 md:-translate-y-1/2')}
                                >
                                    <ChevronLeftIcon aria-hidden />
                                </button>
                            )}
                            <div aria-live="polite" className="col-start-2 row-start-1 text-center text-sm">
                                <DialogPrimitive.DialogTitle className="line-clamp-2 font-medium wrap-anywhere">
                                    {visible.title}
                                </DialogPrimitive.DialogTitle>
                                {visible.place && <p className="mt-1 truncate text-white/70">{visible.place}</p>}
                            </div>
                            {next && (
                                <button
                                    type="button"
                                    aria-label={t('larger_image.next')}
                                    onClick={() => step(1)}
                                    className={cn(
                                        roundButton,
                                        'col-start-3 row-start-1 md:absolute md:top-1/2 md:right-6 md:-translate-y-1/2',
                                    )}
                                >
                                    <ChevronRightIcon aria-hidden />
                                </button>
                            )}
                        </div>
                    </>
                )}
            </DialogPrimitive.DialogContent>
        </DialogPrimitive.Dialog>
    );
}

/**
 * The image whole, as large as the window allows but, on a computer, not much larger than its original. The reduced one
 * that the page already has shows until the larger one is there. Without any, as for an image saved before that width
 * existed (see `docs/images.md`), it's the widest reduced one.
 */
function Picture({ image, title }: LargerImage) {
    const { src: widest, larger, width, height } = image;
    const [loaded, setLoaded] = useState<string>();

    useEffect(() => {
        const loading = new Image();
        loading.onload = () => setLoaded(loading.src);
        loading.onerror = () => {
            loading.onerror = null;
            if (larger) loading.src = widest;
        };
        loading.src = larger ?? widest;

        return () => {
            // Another one shows: this one is no longer needed.
            loading.onload = loading.onerror = null;
            loading.src = '';
        };
    }, [larger, widest]);

    return (
        <img
            {...imageAttributes(image)}
            {...(loaded && { src: loaded, srcSet: undefined, sizes: undefined })}
            alt={title}
            draggable={false}
            style={
                {
                    '--highest': `calc((100dvh - 10.5rem) * ${width / height})`,
                    '--original': `${width}px`,
                    aspectRatio: `${width} / ${height}`,
                } as CSSProperties
            }
            className="h-auto w-[min(100%,var(--highest))] md:w-[min(100%,var(--highest),max(var(--original),24rem))] md:rounded-lg"
        />
    );
}
