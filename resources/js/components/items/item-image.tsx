import { MissingImage } from '@/components/missing-image';
import { imageSize, type ShownImage } from '@/lib/images';

/** The image at the left of a card, whole, or a grey rectangle as wide when there is none. */
export function ItemImage({ image }: { image?: ShownImage | null }) {
    return (
        <div className="w-22 shrink-0 @sm:w-32">
            {image ? (
                // The title beside it names the item: a screen reader has nothing more to say.
                <img {...image} alt="" loading="lazy" style={imageSize(image)} className="rounded-md" />
            ) : (
                <MissingImage />
            )}
        </div>
    );
}
