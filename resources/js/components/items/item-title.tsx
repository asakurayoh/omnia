import { toast } from '@ui-sdk/react/toast';

import { isOne, type Translate } from '@/lib/i18n';
import { plainText, renderHeader, type TitleValues, untitled } from '@/lib/item-header';
import { capitalize, lowercaseName, nameForm } from '@/lib/text';
import type { TypeHeader, TypeName } from '@/types';

/** What the texts about an item or an entity need of its type. */
type NamingType = Pick<TypeName, 'singular' | 'gender'> & { header: TypeHeader };

/** The title of the form for a new item or entity of a type, like « Nouvel album » in French. */
export function newItemTitle({ singular, gender }: Pick<TypeName, 'singular' | 'gender'>, t: Translate): string {
    const name = lowercaseName(singular.trim());

    return t(`items.new_${nameForm(name, gender, t.locale)}`, { name });
}

/** What the button that adds an item or an entity of a type says, like “Add an author”. */
export function addText({ singular, gender }: Pick<TypeName, 'singular' | 'gender'>, t: Translate): string {
    const name = lowercaseName(singular.trim());

    return t(`entities.add_${nameForm(name, gender, t.locale)}`, { name });
}

/** The title of a type's empty list, like “No books yet”. */
export function emptyTitle({ singular, plural, gender }: TypeName, t: Translate): string {
    return t(`entities.empty_title_${gender}`, {
        singular: lowercaseName(singular.trim()),
        plural: lowercaseName(plural.trim()),
    });
}

/** How many items or entities of a type there are, like “3 books”. */
export function countText({ singular, plural }: Pick<TypeName, 'singular' | 'plural'>, count: number, t: Translate) {
    return t('filters.results', { count, name: lowercaseName((isOne(count, t) ? singular : plural).trim()) });
}

/** How many other items lose a link when an item is deleted, or `several`; nothing when none does. */
export function losingLinksText(count: number, t: Translate, several = false): string | undefined {
    if (count === 0) return undefined;

    return t(`item_links.losing_${several ? 'several_' : ''}${isOne(count, t) ? 'one' : 'other'}`, { count });
}

/** The end of the key of a text about `countText`, which agrees with it in gender and in number. */
export function countForm({ gender }: Pick<TypeName, 'gender'>, count: number, t: Translate) {
    return `${gender}_${isOne(count, t) ? 'one' : 'other'}` as const;
}

/** What the list of a type says when nothing matches its filters, like “No matching books”. */
export function noMatchTitle({ singular, plural, gender }: TypeName, t: Translate): string {
    return t(`filters.no_match_title_${gender}`, {
        singular: lowercaseName(singular.trim()),
        plural: lowercaseName(plural.trim()),
    });
}

/** The title of an item or an entity as plain text, from its type's header, or “Untitled book” when no template is usable. */
export function itemTitle(type: NamingType, values: TitleValues, t: Translate): string {
    const rendered = renderHeader(type.header.templates, values);

    return rendered ? plainText(rendered.title) : untitled(type.singular, t);
}

/**
 * “Book **Dune** added.”, in the gender of its type. The page shows it rather than the server, since
 * `renderHeader` gives the title.
 */
export function toastItem(outcome: 'added' | 'saved' | 'deleted', type: NamingType, values: TitleValues, t: Translate) {
    toast.success(
        t.rich(`items.${outcome}_${type.gender}`, {
            type: capitalize(type.singular.trim()),
            name: <strong className="font-semibold">{itemTitle(type, values, t)}</strong>,
        }),
    );
}
