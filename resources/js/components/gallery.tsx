import { ImageIcon } from 'lucide-react';
import { useLayoutEffect, useRef, useState } from 'react';

import { LargerImageButton, useLargerImages } from '@/components/larger-image';
import { shownInRow } from '@/lib/galleries';
import { useTranslation } from '@/lib/i18n';
import { imageAttributes, type ShownImage } from '@/lib/images';
import { cn } from '@/lib/utils';

/** An image shown `height` pixels high: the browser chooses the smallest file that is sharp at its width. */
function thumbnail(image: ShownImage, height: number): ShownImage {
    return { ...image, sizes: image.srcSet && `${Math.ceil((height * image.width) / image.height)}px` };
}

/** An image whole, as high as what is around it, with a width that follows. An example has no `src`: a grey tile. */
export function Thumbnail({ image, height, alt }: { image: ShownImage; height: number; alt: string }) {
    const style = { aspectRatio: `${image.width} / ${image.height}` };
    if (!image.src) {
        return (
            <span
                role="img"
                aria-label={alt}
                style={style}
                className="bg-muted text-muted-foreground flex h-full max-w-full min-w-6 items-center justify-center rounded-md"
            >
                <ImageIcon aria-hidden className="size-5 opacity-60" />
            </span>
        );
    }

    return (
        <img
            {...imageAttributes(thumbnail(image, height))}
            alt={alt}
            loading="lazy"
            draggable={false}
            style={style}
            className="bg-muted h-full w-auto max-w-full min-w-6 rounded-md object-contain"
        />
    );
}

/** Between two thumbnails of a card, in pixels, as `gap-1.5`. */
const gap = 6;

/**
 * The images of a gallery: on a card, a single row, then a tile that counts the others and shows them in place; on the
 * page of its item or entity, `large`, all of them. How many fit in the row depends on the width of each image. Each
 * opens larger, those behind the tile included, over `name`, the title of the item or entity, and `label`, the name of
 * the property; without a name, as in an example, none does.
 */
export function Gallery({
    images,
    label = '',
    name,
    large,
}: {
    images: ShownImage[];
    label?: string;
    name?: string;
    large?: boolean;
}) {
    const t = useTranslation();
    const height = large ? 96 : 52;
    const larger = useLargerImages(
        images.map((image, index) => ({
            image: thumbnail(image, height),
            title: name ?? '',
            place: t('larger_image.place', { name: label, position: index + 1, count: images.length }),
        })),
    );
    const list = useRef<HTMLUListElement>(null);
    const [fitting, setFitting] = useState(1);
    const [expanded, setExpanded] = useState(false);
    const focusNext = useRef(false);
    const inRow = !large && !expanded;
    const shown = inRow ? images.slice(0, fitting) : images;
    const others = images.length - shown.length;

    useLayoutEffect(() => {
        if (!inRow) return;
        const row = list.current!;
        const measure = () => {
            const { clientWidth: width, firstElementChild: first } = row;
            const ratios = images.map((image) => image.width / image.height);
            setFitting(shownInRow(ratios, { width, height: first?.clientHeight ?? 0, gap }));
        };
        measure();
        const observer = new ResizeObserver(measure);
        observer.observe(row);

        return () => observer.disconnect();
    }, [images, inRow]);

    // The tile that had the focus is gone: the first of the images that took its place gets it.
    useLayoutEffect(() => {
        if (!expanded || !focusNext.current) return;
        focusNext.current = false;
        const first = list.current?.querySelectorAll<HTMLElement>('li')[fitting];
        (first?.querySelector('button') ?? first)?.focus();
    }, [expanded, fitting]);

    return (
        <>
            <ul
                ref={list}
                className={cn('flex w-full', large ? 'flex-wrap gap-2' : 'gap-1.5', expanded && 'flex-wrap')}
            >
                {shown.map((image, index) => (
                    <li
                        key={image.src || index}
                        tabIndex={-1}
                        className={cn(
                            'outline-none',
                            large ? 'h-22 max-w-full md:h-24' : 'h-11 max-w-full @sm:h-13',
                            // Alone beside the tile, it can be too wide.
                            inRow && shown.length === 1 ? 'min-w-0' : 'shrink-0',
                        )}
                    >
                        {name !== undefined && image.src ? (
                            <LargerImageButton
                                image={image}
                                label={t('larger_image.open_position', { position: index + 1, count: images.length })}
                                onOpen={larger.open}
                                className="h-full max-w-full"
                            >
                                <Thumbnail image={image} height={height} alt="" />
                            </LargerImageButton>
                        ) : (
                            <Thumbnail
                                image={image}
                                height={height}
                                alt={t('gallery.image', { position: index + 1, count: images.length })}
                            />
                        )}
                    </li>
                ))}
                {others > 0 && (
                    <li className="h-11 shrink-0 @sm:h-13">
                        <button
                            type="button"
                            aria-label={t(others === 1 ? 'gallery.show_other_one' : 'gallery.show_other_other', {
                                count: others,
                            })}
                            onClick={() => {
                                focusNext.current = true;
                                setExpanded(true);
                            }}
                            className="bg-muted hover:bg-muted/70 focus-visible:ring-ring/50 aspect-square h-full rounded-md text-sm font-medium outline-none focus-visible:ring-[3px]"
                        >
                            +{others}
                        </button>
                    </li>
                )}
            </ul>
            {larger.dialog}
        </>
    );
}
