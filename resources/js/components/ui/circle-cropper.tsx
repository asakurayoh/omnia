import {
    ImageCropper,
    ImageCropperHandle,
    ImageCropperImage,
    ImageCropperSelection,
    ImageCropperViewport,
} from '@ui-sdk/react/image-cropper';

import { useTranslation } from '@/lib/i18n';
import { maxZoom, toOriginal, toShown } from '@/lib/image-area';
import type { ShownImage } from '@/lib/images';
import { cn } from '@/lib/utils';
import type { ImageArea } from '@/types';

/** Inside the corners of the square around the circle, so that the edges of the image never cut them. */
const handles = [
    { position: 'nw', label: 'image.area_top_left', className: '' },
    { position: 'ne', label: 'image.area_top_right', className: '-translate-x-full' },
    { position: 'sw', label: 'image.area_bottom_left', className: '-translate-y-full' },
    { position: 'se', label: 'image.area_bottom_right', className: '-translate-x-full -translate-y-full' },
] as const;

/**
 * The whole image, darker outside a circle that the user moves and resizes, with a mouse, a finger or the keyboard. It
 * fills its place, which has the proportions of the image. UI SDK marks its image cropper experimental: only this file
 * uses it. `area` is where it starts; give another image another `key`.
 */
export function CircleCropper({
    image,
    area,
    onAreaChange,
}: {
    image: ShownImage;
    area: ImageArea;
    onAreaChange: (area: ImageArea) => void;
}) {
    const t = useTranslation();
    const { x, y, size } = toShown(area, image);

    return (
        <ImageCropper
            aria-label={t('image.area')}
            // One file, and not the best for the screen: the area is in its pixels.
            src={image.src}
            aspectRatio={1}
            shape="circle"
            maxZoom={maxZoom}
            defaultCrop={{ x, y, width: size, height: size }}
            onCropChange={(crop, details) => {
                // The server only knows the image upright.
                if (details.reason === 'rotate-key') details.cancel();
                else if (details.reason !== 'image-load') {
                    onAreaChange(toOriginal({ x: crop.x, y: crop.y, size: crop.width }, image));
                }
            }}
            className="size-full"
        >
            <ImageCropperViewport className="size-full">
                <ImageCropperImage alt="" className="size-full" />
                <ImageCropperSelection
                    aria-label={t('image.area')}
                    // The library says these in English.
                    aria-roledescription={t('image.area_role')}
                    aria-valuetext={t('image.area_position', { size: area.size, x: area.x, y: area.y })}
                    className="rounded-full border-2 border-white shadow-[0_0_0_100rem_rgb(0_0_0/0.55)] outline-none focus-visible:outline-3 focus-visible:outline-offset-1 focus-visible:outline-sky-400"
                />
                {handles.map(({ position, label, className }) => (
                    <ImageCropperHandle
                        key={position}
                        position={position}
                        aria-label={t(label)}
                        aria-roledescription={t('image.area_handle')}
                        aria-valuetext={t('image.area_size', { size: area.size })}
                        className={cn(
                            'size-3 rounded-full border border-black/40 bg-white shadow-sm outline-none before:absolute before:-inset-2 focus-visible:outline-3 focus-visible:outline-sky-400 pointer-coarse:before:-inset-3',
                            className,
                        )}
                    />
                ))}
            </ImageCropperViewport>
        </ImageCropper>
    );
}
