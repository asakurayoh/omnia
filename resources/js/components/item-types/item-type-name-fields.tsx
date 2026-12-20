import { usePage } from '@inertiajs/react';
import { useState } from 'react';

import { FieldHelp } from '@/components/field-help';
import { Field, FieldError, FieldGroup, FieldLabel } from '@/components/ui/field';
import { Input } from '@/components/ui/input';
import { SegmentedControl, SegmentedControlItem } from '@/components/ui/segmented-control';
import { type Locale, type TranslationKey, useTranslation } from '@/lib/i18n';
import { pluralSuggestions } from '@/lib/plural';
import { slug } from '@/lib/slug';
import { cn } from '@/lib/utils';
import type { Gender, ItemTypeName } from '@/types';

export const genders: { gender: Gender; label: TranslationKey }[] = [
    { gender: 'masculine', label: 'item_types.masculine' },
    { gender: 'feminine', label: 'item_types.feminine' },
];

/** Messages from the server, by field. */
export type NameErrors = Partial<Record<keyof ItemTypeName, string>>;

export const emptyName: ItemTypeName = { singular: '', plural: '', gender: 'masculine', slug: '' };

const slugFormat = /^[a-z0-9]+(?:-[a-z0-9]+)*$/;

export function isSlug(value: string): boolean {
    return slugFormat.test(value);
}

/** The French example of the gender field: it is French whatever the application's language. */
function genderExample(singular: string, gender: Gender): string | null {
    const name = singular.trim();
    if (!name) return null;

    // An acronym like "DVD" keeps its capitals.
    const lowered = /^.\p{Lu}/u.test(name) ? name : name.charAt(0).toLowerCase() + name.slice(1);

    return `${gender === 'feminine' ? 'Nouvelle' : 'Nouveau'} ${lowered}`;
}

type Props = {
    value: ItemTypeName;
    onChange: (value: ItemTypeName) => void;
    errors: NameErrors;
    /** When creating, the plural follows the singular and the slug follows the plural, until either is edited. */
    autoFill: boolean;
};

/** Step 1 of the item type wizard: its names, its gender in French and its slug. */
export function ItemTypeNameFields({ value, onChange, errors, autoFill }: Props) {
    const t = useTranslation();
    const { locale } = usePage<{ locale: Locale }>().props;
    const suggestions = pluralSuggestions(value.singular, locale);
    const example = genderExample(value.singular, value.gender);
    // Coming back to this step, a plural or slug typed by hand stays as it is.
    const [pluralEdited, setPluralEdited] = useState(
        !autoFill || (value.plural !== '' && !suggestions.includes(value.plural)),
    );
    const [slugEdited, setSlugEdited] = useState(!autoFill || (value.slug !== '' && value.slug !== slug(value.plural)));

    const withPlural = (name: ItemTypeName, plural: string): ItemTypeName => ({
        ...name,
        plural,
        slug: slugEdited ? name.slug : slug(plural),
    });

    const changeSingular = (singular: string) => {
        const next = { ...value, singular };

        onChange(pluralEdited ? next : withPlural(next, pluralSuggestions(singular, locale)[0] ?? ''));
    };

    const changePlural = (plural: string) => {
        setPluralEdited(plural !== '');
        onChange(withPlural(value, plural));
    };

    const changeSlug = (text: string) => {
        setSlugEdited(text !== '');
        onChange({ ...value, slug: text });
    };

    return (
        <FieldGroup>
            <div className="grid gap-6 sm:grid-cols-2">
                <Field data-invalid={!!errors.singular}>
                    <FieldLabel htmlFor="singular">{t('item_types.singular')}</FieldLabel>
                    <Input
                        id="singular"
                        value={value.singular}
                        onChange={(event) => changeSingular(event.target.value)}
                        autoComplete="off"
                        autoFocus
                        aria-invalid={!!errors.singular}
                    />
                    <FieldError>{t.message(errors.singular)}</FieldError>
                </Field>
                <Field data-invalid={!!errors.plural}>
                    <FieldLabel htmlFor="plural">{t('item_types.plural')}</FieldLabel>
                    <Input
                        id="plural"
                        value={value.plural}
                        onChange={(event) => changePlural(event.target.value)}
                        autoComplete="off"
                        aria-invalid={!!errors.plural}
                    />
                    {suggestions.some((suggestion) => suggestion !== value.plural) && (
                        <div className="flex flex-wrap items-center gap-1.5">
                            <span className="text-muted-foreground text-xs">{t('item_types.plural_suggestions')}</span>
                            {suggestions.map((suggestion) => (
                                <button
                                    key={suggestion}
                                    type="button"
                                    onClick={() => changePlural(suggestion)}
                                    aria-pressed={suggestion === value.plural}
                                    className={cn(
                                        'focus-visible:ring-ring/50 rounded-full border px-2.5 py-0.5 text-xs font-medium transition-colors outline-none focus-visible:ring-[3px]',
                                        suggestion === value.plural
                                            ? 'border-primary bg-primary text-primary-foreground'
                                            : 'hover:bg-accent',
                                    )}
                                >
                                    {suggestion}
                                </button>
                            ))}
                        </div>
                    )}
                    <FieldError>{t.message(errors.plural)}</FieldError>
                </Field>
            </div>
            <Field>
                <div className="flex items-center gap-1.5">
                    <FieldLabel id="gender-label">{t('item_types.gender')}</FieldLabel>
                    <FieldHelp label={t('common.help')}>
                        {t('item_types.gender_description')}
                        {example && ` ${t('item_types.gender_example', { example })}`}
                    </FieldHelp>
                </div>
                {/* A vertical field stretches its children: the wrapper keeps the control its own width. */}
                <div>
                    <SegmentedControl<Gender>
                        value={value.gender}
                        onValueChange={(gender) => gender && onChange({ ...value, gender })}
                        aria-labelledby="gender-label"
                    >
                        {genders.map(({ gender, label }) => (
                            <SegmentedControlItem key={gender} value={gender}>
                                {t(label)}
                            </SegmentedControlItem>
                        ))}
                    </SegmentedControl>
                </div>
            </Field>
            <Field data-invalid={!!errors.slug}>
                <div className="flex items-center gap-1.5">
                    <FieldLabel htmlFor="slug">{t('item_types.slug')}</FieldLabel>
                    <FieldHelp label={t('common.help')}>{t('item_types.slug_description')}</FieldHelp>
                </div>
                <Input
                    id="slug"
                    value={value.slug}
                    onChange={(event) => changeSlug(event.target.value)}
                    autoComplete="off"
                    spellCheck={false}
                    className="font-mono"
                    aria-invalid={!!errors.slug}
                />
                <FieldError>{t.message(errors.slug)}</FieldError>
            </Field>
        </FieldGroup>
    );
}
