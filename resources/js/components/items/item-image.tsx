import { MissingImage } from '@/components/missing-image';
import { imageSize, type ShownImage } from '@/lib/images';
import { cn } from '@/lib/utils';

/** The image of a card or, `large`, of a page, whole, or a grey rectangle as wide when there is none. */
export function ItemImage({ image, large }: { image?: ShownImage | null; large?: boolean }) {
    return (
        <div className={cn('shrink-0', large ? 'w-65 max-w-full' : 'w-22 @sm:w-32')}>
            {image ? (
                // The title beside it names the item: a screen reader has nothing more to say.
                <img
                    {...image}
                    sizes={large ? '260px' : image.sizes}
                    alt=""
                    loading="lazy"
                    style={imageSize(image, large ? 30 : undefined)}
                    className="rounded-md"
                />
            ) : (
                <MissingImage iconClassName={large ? 'size-8' : undefined} />
            )}
        </div>
    );
}
