import { useState } from 'react';

import { FieldHelp } from '@/components/field-help';
import { newItemTitle } from '@/components/items/item-title';
import { useTypeFamily } from '@/components/types/type-family';
import { Checkbox } from '@/components/ui/checkbox';
import { Field, FieldError, FieldGroup, FieldLabel } from '@/components/ui/field';
import { Input } from '@/components/ui/input';
import { SegmentedControl, SegmentedControlItem } from '@/components/ui/segmented-control';
import { type TranslationKey, translator, useTranslation } from '@/lib/i18n';
import { pluralSuggestions } from '@/lib/plural';
import { slug } from '@/lib/slug';
import { cn } from '@/lib/utils';
import type { Gender, TypeDefinition, TypeName } from '@/types';

export const genders: { gender: Gender; label: TranslationKey }[] = [
    { gender: 'masculine', label: 'types.masculine' },
    { gender: 'feminine', label: 'types.feminine' },
];

/** Messages from the server, by field. */
export type NameErrors = Partial<Record<keyof TypeName, string>>;

export const emptyName: TypeName = { singular: '', plural: '', gender: 'masculine', slug: '' };

const slugFormat = /^[a-z0-9]+(?:-[a-z0-9]+)*$/;

export function isSlug(value: string): boolean {
    return slugFormat.test(value);
}

/** The French example of the gender field: it is French whatever the application's language. */
function genderExample(name: TypeName): string | null {
    return name.singular.trim() ? newItemTitle(name, translator('fr')) : null;
}

/** What an entity type allows its entities. */
const options = [
    {
        option: 'allows_image',
        id: 'allows-image',
        label: 'entity_types.allows_image',
        description: 'entity_types.allows_image_description',
    },
    {
        option: 'has_page',
        id: 'has-page',
        label: 'entity_types.has_page',
        description: 'entity_types.has_page_description',
    },
] as const;

type Props = {
    value: TypeDefinition;
    onChange: (value: TypeDefinition) => void;
    errors: NameErrors;
    /** When creating, the plural follows the singular and the slug follows the plural, until either is edited. */
    autoFill: boolean;
};

/**
 * Step 1 of the wizard: the names of the type, its gender in French and its slug, and whether the entities of an entity
 * type can have an image, and have a page.
 */
export function TypeNameFields({ value, onChange, errors, autoFill }: Props) {
    const t = useTranslation();
    const { texts, recordOptions } = useTypeFamily();
    const suggestions = pluralSuggestions(value.singular, t.locale);
    const example = genderExample(value);
    // Coming back to this step, a plural or slug typed by hand stays as it is.
    const [pluralEdited, setPluralEdited] = useState(
        !autoFill || (value.plural !== '' && !suggestions.includes(value.plural)),
    );
    const [slugEdited, setSlugEdited] = useState(!autoFill || (value.slug !== '' && value.slug !== slug(value.plural)));

    const withPlural = (name: TypeDefinition, plural: string): TypeDefinition => ({
        ...name,
        plural,
        slug: slugEdited ? name.slug : slug(plural),
    });

    const changeSingular = (singular: string) => {
        const next = { ...value, singular };

        onChange(pluralEdited ? next : withPlural(next, pluralSuggestions(singular, t.locale)[0] ?? ''));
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
                    <FieldLabel htmlFor="singular" required>
                        {t('types.singular')}
                    </FieldLabel>
                    <Input
                        id="singular"
                        value={value.singular}
                        onChange={(event) => changeSingular(event.target.value)}
                        autoComplete="off"
                        autoFocus
                        aria-required
                        aria-invalid={!!errors.singular}
                    />
                    <FieldError>{t.message(errors.singular)}</FieldError>
                </Field>
                <Field data-invalid={!!errors.plural}>
                    <FieldLabel htmlFor="plural" required>
                        {t('types.plural')}
                    </FieldLabel>
                    <Input
                        id="plural"
                        value={value.plural}
                        onChange={(event) => changePlural(event.target.value)}
                        autoComplete="off"
                        aria-required
                        aria-invalid={!!errors.plural}
                    />
                    {suggestions.some((suggestion) => suggestion !== value.plural) && (
                        <div className="flex flex-wrap items-center gap-1.5">
                            <span className="text-muted-foreground text-xs">{t('types.plural_suggestions')}</span>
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
                    <FieldLabel id="gender-label">{t('types.gender')}</FieldLabel>
                    <FieldHelp label={t('common.help')}>
                        {t('types.gender_description')}
                        {example && ` ${t('types.gender_example', { example })}`}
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
                    <FieldLabel htmlFor="slug" required>
                        {t('types.slug')}
                    </FieldLabel>
                    <FieldHelp label={t('common.help')}>{t(`${texts}.slug_description`)}</FieldHelp>
                </div>
                <Input
                    id="slug"
                    value={value.slug}
                    onChange={(event) => changeSlug(event.target.value)}
                    autoComplete="off"
                    spellCheck={false}
                    className="font-mono"
                    aria-required
                    aria-invalid={!!errors.slug}
                />
                <FieldError>{t.message(errors.slug)}</FieldError>
            </Field>
            {recordOptions && (
                <div className="flex flex-col gap-3">
                    {options.map(({ option, id, label, description }) => (
                        <Field key={option} orientation="horizontal">
                            <Checkbox
                                id={id}
                                checked={value[option] ?? false}
                                onCheckedChange={(checked) => onChange({ ...value, [option]: checked === true })}
                            />
                            <div className="flex items-center gap-1.5">
                                <FieldLabel htmlFor={id}>{t(label)}</FieldLabel>
                                <FieldHelp label={t('common.help')}>{t(description)}</FieldHelp>
                            </div>
                        </Field>
                    ))}
                </div>
            )}
        </FieldGroup>
    );
}
