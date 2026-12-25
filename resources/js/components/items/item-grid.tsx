import { CardHeading } from '@/components/card-heading';
import { EntityHrefContext } from '@/components/entities/entity-link';
import { itemTitle } from '@/components/items/item-title';
import { type Selecting, SelectButton } from '@/components/items/select-button';
import { MissingImage } from '@/components/missing-image';
import type { EntityLinks } from '@/hooks/use-entity-links';
import { useTranslation } from '@/lib/i18n';
import { imageAttributes, savedImage, type ShownImage } from '@/lib/images';
import type { TitleValues } from '@/lib/item-header';
import { cn } from '@/lib/utils';
import type { Item, ItemType } from '@/types';

/**
 * Some of the user's items as a grid of images, each with its title under it. Two rows of the grid make a row of tiles,
 * three while selecting, so that its images end at the same height and its titles start at the same one.
 */
export function ItemGrid({
    items,
    itemTypes,
    links,
    hideType,
    selectingOf,
}: {
    items: Item[];
    itemTypes: ItemType[];
    links: EntityLinks;
    /** On the page of a type, which already says it. */
    hideType?: boolean;
    /** While the user selects items: whether this one is, with what changes it. */
    selectingOf?: (item: Item) => Selecting;
}) {
    const types = new Map(itemTypes.map((itemType) => [itemType.id, itemType]));

    return (
        // The entities of a title are plain text here: the whole tile leads to its item.
        <EntityHrefContext value={() => undefined}>
            <ul className="grid grid-cols-2 gap-x-4 sm:grid-cols-3 lg:grid-cols-4">
                {items.map((item) => {
                    const itemType = types.get(item.item_type_id);
                    if (!itemType) return null;
                    const path = `/items/${item.id}`;

                    return (
                        <Tile
                            key={item.id}
                            path={path}
                            titleValues={links.named(itemType.properties, item.values)}
                            image={item.image && savedImage(path, item.image)}
                            itemType={itemType}
                            hideType={hideType}
                            selecting={selectingOf?.(item)}
                        />
                    );
                })}
            </ul>
        </EntityHrefContext>
    );
}

/** The whole tile is the link of its title or, while selecting, its button. */
const wholeTile = 'after:absolute after:inset-0';

function Tile({
    path,
    titleValues,
    image,
    itemType,
    hideType,
    selecting,
}: {
    path: string;
    titleValues: TitleValues;
    image: ShownImage | null;
    itemType: ItemType;
    hideType?: boolean;
    selecting?: Selecting;
}) {
    const t = useTranslation();

    return (
        <li
            className={cn(
                'relative grid grid-cols-[minmax(0,1fr)] grid-rows-subgrid gap-y-3',
                selecting ? 'row-span-3 mb-4 rounded-xl border p-3 shadow-sm' : 'row-span-2 mb-8',
                selecting?.selected && 'border-primary ring-primary ring-1',
            )}
        >
            <div className="self-end">{image ? <TileImage image={image} /> : <MissingImage />}</div>
            <div className="min-w-0">
                <CardHeading
                    place="tile"
                    singular={itemType.singular}
                    header={itemType.header}
                    values={titleValues}
                    href={selecting ? undefined : path}
                    linkClassName={cn(
                        wholeTile,
                        'focus-visible:after:ring-ring/50 outline-none after:rounded-md focus-visible:after:ring-[3px]',
                    )}
                />
                {!hideType && <p className="text-muted-foreground mt-0.5 text-xs">{itemType.singular}</p>}
            </div>
            {selecting && (
                <SelectButton
                    {...selecting}
                    name={itemTitle(itemType, titleValues, t)}
                    className={cn(wholeTile, 'w-full after:rounded-xl max-sm:has-[>svg]:px-1.5')}
                />
            )}
        </li>
    );
}

/** Whole, as wide as the tile, or narrower when it's taller than 2:3. */
function TileImage({ image }: { image: ShownImage }) {
    const { width, height } = image;

    return (
        // The title under it names the item: a screen reader has nothing more to say.
        <img
            {...imageAttributes(image)}
            sizes="(min-width: 1024px) 165px, (min-width: 640px) 200px, 45vw"
            alt=""
            loading="lazy"
            style={{ width: `${Math.min(100, (150 * width) / height)}%`, aspectRatio: `${width} / ${height}` }}
            className="rounded-md"
        />
    );
}
