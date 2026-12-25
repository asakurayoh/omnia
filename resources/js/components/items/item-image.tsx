import { LargerImageButton, type OpenLarger, useLargerImages } from '@/components/larger-image';
import { MissingImage } from '@/components/missing-image';
import { useTranslation } from '@/lib/i18n';
import { imageAttributes, imageSize, type ShownImage } from '@/lib/images';
import { cn } from '@/lib/utils';

/** The image of a card or, `large`, of a page, whole, or a grey rectangle as wide when there is none. */
export function ItemImage({
    image,
    large,
    larger,
}: {
    image?: ShownImage | null;
    large?: boolean;
    /** What opens it larger, with the title that names it; an example doesn't open. */
    larger?: { name: string; onOpen: OpenLarger };
}) {
    const t = useTranslation();
    const size = image && imageSize(image, large ? 30 : undefined);
    const shown = image && (
        // The title beside it names the item: a screen reader has nothing more to say.
        <img
            {...imageAttributes(image)}
            alt=""
            loading="lazy"
            style={larger ? undefined : size!}
            className={cn('rounded-md', larger && 'size-full')}
        />
    );

    return (
        <div className={cn('shrink-0', large ? 'w-65 max-w-full' : 'w-22 @sm:w-32')}>
            {image && larger ? (
                <LargerImageButton
                    image={image}
                    label={t('larger_image.open', { name: larger.name })}
                    onOpen={larger.onOpen}
                    style={size!}
                >
                    {shown}
                </LargerImageButton>
            ) : (
                (shown ?? <MissingImage iconClassName={large ? 'size-8' : undefined} />)
            )}
        </div>
    );
}

/** The image of the page of an item or of an entity, which opens larger alone: nothing comes before nor after it. */
export function PageImage({ image, name }: { image: ShownImage | null; name: string }) {
    const shown = image && { ...image, sizes: '260px' };
    const larger = useLargerImages(shown ? [{ image: shown, title: name }] : []);

    return (
        <>
            <ItemImage large image={shown} larger={{ name, onOpen: larger.open }} />
            {larger.dialog}
        </>
    );
}
