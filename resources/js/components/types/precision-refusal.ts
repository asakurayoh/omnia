import type { Refusal } from '@/components/refusal-dialog';
import { datePrecisions, refusedDates } from '@/lib/dates';
import type { Translate } from '@/lib/i18n';
import type { DateUses, Property } from '@/types';

type DateProperty = Pick<Property, 'label' | 'rules' | 'link_value'>;

/** The title of the refusal: “The precision of First published can’t be set to Year”. */
export function precisionTitle({ label, rules, link_value: linkValue }: DateProperty, t: Translate): string {
    const [name, precision] = rules?.precision
        ? [label, rules.precision]
        : [linkValue?.label ?? label, linkValue?.rules?.precision ?? 'day'];

    return t('properties.precision_used_title', { name, precision: t(`dates.${precision}`) });
}

/**
 * Why the precision of a property, or that of the dates it associates with its entities, can’t be fixed, when its
 * `uses` have dates with another one. `items` names one of them, and several.
 */
export function precisionRefusal(
    property: DateProperty,
    uses: DateUses[],
    items: { one: string; other: string },
    t: Translate,
): Refusal | undefined {
    const precision = property.rules?.precision ?? property.link_value?.rules?.precision;
    if (!precision) return;
    const { total, byPrecision } = refusedDates(uses, precision);
    if (total === 0) return;

    const isMorePrecise = datePrecisions.indexOf(byPrecision[0].precision) > datePrecisions.indexOf(precision);
    const compared = precision === 'month' && byPrecision.length > 1 ? 'other' : isMorePrecise ? 'more' : 'less';
    const count = total === 1 ? 'one' : 'other';

    return {
        title: precisionTitle(property, t),
        description: t(`properties.dates_${comparisons[compared]}_${count}`, {
            count: total,
            items: items[count],
            dates: t.list(
                byPrecision.map(({ precision, count }) => {
                    const inPrecision = t(`properties.dates_to_${precision}`);

                    return byPrecision.length > 1 ? `${count} ${inPrecision}` : inPrecision;
                }),
            ),
        }),
    };
}

const comparisons = { more: 'more_precise', less: 'less_precise', other: 'other_precision' } as const;
