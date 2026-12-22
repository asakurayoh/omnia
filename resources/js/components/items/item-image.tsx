import { ImageIcon } from 'lucide-react';

import { imageSize, type ShownImage } from '@/lib/images';

/** The image at the left of a card, whole, or a grey square as wide when there is none. */
export function ItemImage({ image }: { image?: ShownImage | null }) {
    return (
        <div className="w-22 shrink-0 @sm:w-32">
            {image ? (
                // The title beside it names the item: a screen reader has nothing more to say.
                <img {...image} alt="" loading="lazy" style={imageSize(image)} className="rounded-md" />
            ) : (
                <div className="bg-muted text-muted-foreground flex aspect-square items-center justify-center rounded-md">
                    <ImageIcon aria-hidden className="size-6 opacity-60" />
                </div>
            )}
        </div>
    );
}
