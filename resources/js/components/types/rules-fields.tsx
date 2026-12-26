import { Field, FieldError, FieldLabel } from '@/components/ui/field';
import { Input } from '@/components/ui/input';
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select';
import { cutDate, datePrecisions, showDate } from '@/lib/dates';
import { type TranslationKey, useTranslation } from '@/lib/i18n';
import { defaultImages, type LimitName, limitsOf, maxTextLength, type RulesDraft } from '@/lib/property-rules';
import { cn } from '@/lib/utils';
import type { DatePrecision, PropertyKind, TextFormat } from '@/types';

type FormatChoice = TextFormat | 'any';

export const textFormats: { format: FormatChoice; label: TranslationKey; hint?: TranslationKey }[] = [
    { format: 'any', label: 'properties.format_any' },
    { format: 'isbn', label: 'properties.format_isbn', hint: 'properties.format_isbn_hint' },
    { format: 'barcode', label: 'properties.format_barcode', hint: 'properties.format_barcode_hint' },
];

type PrecisionChoice = DatePrecision | 'any';

/** What the precisions of a date look like. */
const exampleDate = '1965-08-01';

export const limitLabels: Record<LimitName, TranslationKey> = {
    min_length: 'properties.min_length',
    max_length: 'properties.max_length',
    min: 'properties.min',
    max: 'properties.max',
    max_images: 'properties.max_images',
};

/** The rules of a property, or of the value it associates with each entity: those of its kind, or nothing. */
export function RulesFields({
    id,
    kind,
    value,
    onChange,
    errorOf,
    onEdit,
}: {
    /** The start of the ids of the fields, and of the names of their inputs. */
    id: string;
    kind: PropertyKind;
    value: RulesDraft;
    onChange: (value: RulesDraft) => void;
    errorOf: (name: LimitName) => string | undefined;
    /** Called on every edit of a limit, even one that leaves it as it was. */
    onEdit: (name: LimitName) => void;
}) {
    const t = useTranslation();
    const limits = limitsOf(kind, value.format);
    const precisions: { precision: PrecisionChoice; label: string; hint: string }[] = [
        { precision: 'any', label: t('properties.precision_any'), hint: t('properties.precision_any_hint') },
        ...datePrecisions.map((precision) => ({
            precision,
            label: t(`dates.${precision}`),
            hint: showDate(cutDate(exampleDate, { precision }), t.locale),
        })),
    ];
    const placeholderOf = (name: LimitName) => {
        if (name === 'max_length' && kind === 'text') return String(maxTextLength);
        if (name === 'max_images') return String(defaultImages);

        return t(name === 'min' || name === 'max' ? 'properties.no_limit' : 'properties.no_length');
    };

    return (
        <>
            {kind === 'text' && (
                <Field>
                    <FieldLabel id={`${id}-format`}>{t('properties.format')}</FieldLabel>
                    <Select<FormatChoice>
                        value={value.format ?? 'any'}
                        onValueChange={(format) => onChange({ ...value, format: format === 'any' ? null : format })}
                        items={textFormats.map(({ format, label }) => ({ value: format, label: t(label) }))}
                    >
                        <SelectTrigger aria-labelledby={`${id}-format`} className="w-full">
                            <SelectValue />
                        </SelectTrigger>
                        <SelectContent>
                            {textFormats.map(({ format, label, hint }) => (
                                <SelectItem key={format} value={format}>
                                    <span>{t(label)}</span>
                                    {hint && <span className="text-muted-foreground text-xs">{t(hint)}</span>}
                                </SelectItem>
                            ))}
                        </SelectContent>
                    </Select>
                </Field>
            )}
            {kind === 'date' && (
                <Field>
                    <FieldLabel id={`${id}-precision`}>{t('properties.precision')}</FieldLabel>
                    <Select<PrecisionChoice>
                        value={value.precision ?? 'any'}
                        onValueChange={(precision) =>
                            onChange({ ...value, precision: precision === 'any' ? null : precision })
                        }
                        items={precisions.map(({ precision, label }) => ({ value: precision, label }))}
                    >
                        <SelectTrigger aria-labelledby={`${id}-precision`} className="w-full">
                            <SelectValue />
                        </SelectTrigger>
                        <SelectContent>
                            {precisions.map(({ precision, label, hint }) => (
                                <SelectItem key={precision} value={precision}>
                                    <span>{label}</span>
                                    <span className="text-muted-foreground text-xs">{hint}</span>
                                </SelectItem>
                            ))}
                        </SelectContent>
                    </Select>
                </Field>
            )}
            {limits && (
                <div className={cn('grid items-start gap-4', limits.length > 1 && 'grid-cols-2')}>
                    {limits.map((name) => {
                        const error = errorOf(name);

                        return (
                            <Field key={name} data-invalid={!!error}>
                                <FieldLabel htmlFor={`${id}-${name}`}>{t(limitLabels[name])}</FieldLabel>
                                <Input
                                    id={`${id}-${name}`}
                                    name={`${id}-${name}`}
                                    type="number"
                                    step="1"
                                    value={value[name]}
                                    onChange={(event) => onChange({ ...value, [name]: event.target.value })}
                                    // Text a number input can't read stays empty as it grows, so editing it changes
                                    // no value.
                                    onInput={() => onEdit(name)}
                                    placeholder={placeholderOf(name)}
                                    aria-invalid={!!error}
                                />
                                <FieldError>{t.message(error)}</FieldError>
                            </Field>
                        );
                    })}
                </div>
            )}
        </>
    );
}
