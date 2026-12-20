import { DragDropProvider } from '@dnd-kit/react';
import { InfoIcon, PlusIcon, TriangleAlertIcon } from 'lucide-react';
import { useState } from 'react';

import { HeaderTemplateCard } from '@/components/item-types/header-template';
import { kindOf } from '@/components/item-types/property-dialog';
import { Alert, AlertDescription } from '@/components/ui/alert';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { Checkbox } from '@/components/ui/checkbox';
import { FieldError } from '@/components/ui/field';
import { SegmentedControl, SegmentedControlItem } from '@/components/ui/segmented-control';
import { type Translate, useTranslation } from '@/lib/i18n';
import {
    type HeaderProperty,
    insertFallbacks,
    fitsHeader,
    maxTemplates,
    optionalEntries,
    renderHeader,
    sampleValues,
    usedProperties,
} from '@/lib/item-header';
import { reorder } from '@/lib/reorder';
import { capitalize, lowercaseName } from '@/lib/text';
import { cn } from '@/lib/utils';
import type { ItemHeader, HeaderTemplate } from '@/types';

/** A template in a form: `key` tells the cards apart, even two identical ones. */
export type TemplateDraft = HeaderTemplate & { key: string };

/** A header in a form, its properties referenced by the keys of the form's properties. */
export type HeaderDraft = Omit<ItemHeader, 'templates'> & { templates: TemplateDraft[] };

export function keyed(template: HeaderTemplate): TemplateDraft {
    return { ...template, key: crypto.randomUUID() };
}

/** The header as the server expects it: no keys, and each property by its slug. */
export function headerFields(draft: HeaderDraft, properties: { key: string; slug: string }[]): ItemHeader {
    const slugs = new Map(properties.map(({ key, slug }) => [key, slug]));
    const entries = (zone: HeaderTemplate['title']) =>
        zone.map((entry) => ({ ...entry, property: slugs.get(entry.property) ?? entry.property }));

    return {
        subtitle_position: draft.subtitle_position,
        templates: draft.templates.map(({ title, subtitle }) => ({
            title: entries(title),
            subtitle: entries(subtitle),
        })),
    };
}

/** Checks what the browser can before sending: a template if anything can be a title, and a title in each. */
export function headerErrors(draft: HeaderDraft, properties: HeaderProperty[]): Record<string, string> {
    const errors: Record<string, string> = {};

    if (draft.templates.length === 0 && properties.some(({ kind }) => fitsHeader(kind))) {
        errors['header.templates'] = 'errors.header_templates_required';
    }
    draft.templates.forEach((template, index) => {
        if (template.title.length === 0) errors[`header.templates.${index}.title`] = 'errors.header_title_required';
    });

    return errors;
}

/** “Untitled book”: what an item shows when no template is usable. */
export function untitled(singular: string, t: Translate): string {
    return capitalize(t('header.untitled', { singular: lowercaseName(singular.trim()) }));
}

type Props = {
    value: HeaderDraft;
    onChange: (value: HeaderDraft) => void;
    properties: HeaderProperty[];
    /** The item type's singular name, for “Untitled book”. */
    singular: string;
    /** The form's errors; those under `header` are shown. */
    errors: Partial<Record<string, string>>;
};

/** Step 3 of the item type wizard: the templates an item's title and subtitle come from, with a live preview. */
export function HeaderEditor({ value, onChange, properties, singular, errors }: Props) {
    const t = useTranslation();
    const [emptied, setEmptied] = useState<string[]>([]);
    const { templates } = value;
    const above = value.subtitle_position === 'above';
    const samples = sampleValues(properties);
    const untitledText = untitled(singular, t);
    const eligible = properties.filter(({ kind }) => fitsHeader(kind));

    const used = new Set(usedProperties(templates));
    const optional = eligible.filter((property) => !property.required && used.has(property.key));
    const values = Object.fromEntries(
        Object.entries(samples).map(([key, sample]) => [key, emptied.includes(key) ? '' : sample]),
    );
    const rendered = renderHeader(templates, values);

    const last = templates.at(-1);
    const lastNeeds = last ? optionalEntries(last, properties).map(({ property }) => property) : [];
    const labelOf = (key: string) => properties.find((property) => property.key === key)?.label ?? key;

    const setTemplates = (changed: TemplateDraft[]) => onChange({ ...value, templates: changed });
    const replace = (index: number, template: TemplateDraft) =>
        setTemplates(templates.map((existing, position) => (position === index ? template : existing)));
    const insertAfter = (index: number, template: TemplateDraft) =>
        setTemplates([...templates.slice(0, index + 1), template, ...templates.slice(index + 1)]);

    return (
        <div className="flex flex-col gap-8">
            <p className="text-muted-foreground text-sm">{t('header.description')}</p>
            <section className="flex flex-col gap-3">
                <div className="flex items-center justify-between gap-3">
                    <h3 className="font-medium">{t('header.preview')}</h3>
                    {rendered ? (
                        <Badge variant="secondary">{t('header.using_template', { n: rendered.template + 1 })}</Badge>
                    ) : (
                        <Badge variant="outline">{t('header.no_usable_template')}</Badge>
                    )}
                </div>
                <div className="bg-muted/40 flex flex-col gap-4 rounded-xl border p-4">
                    <div
                        className={cn(
                            'bg-card flex min-w-0 gap-0.5 rounded-lg border px-4 py-3 break-words whitespace-pre-wrap shadow-xs',
                            above ? 'flex-col-reverse' : 'flex-col',
                        )}
                    >
                        {rendered ? (
                            <>
                                <p className="font-semibold">{rendered.title}</p>
                                {rendered.subtitle && (
                                    <p className="text-muted-foreground text-sm">{rendered.subtitle}</p>
                                )}
                            </>
                        ) : (
                            <p className="text-muted-foreground font-semibold italic">{untitledText}</p>
                        )}
                    </div>
                    {optional.length > 0 && (
                        <div className="flex flex-wrap items-center gap-x-4 gap-y-2">
                            <span className="text-muted-foreground text-xs">{t('header.simulate_empty')}</span>
                            {optional.map((property) => (
                                <label key={property.key} className="flex items-center gap-2 text-sm">
                                    <Checkbox
                                        checked={emptied.includes(property.key)}
                                        onCheckedChange={(checked) =>
                                            setEmptied(
                                                checked === true
                                                    ? [...emptied, property.key]
                                                    : emptied.filter((key) => key !== property.key),
                                            )
                                        }
                                    />
                                    {property.label}
                                </label>
                            ))}
                        </div>
                    )}
                </div>
            </section>
            <section className="flex flex-col gap-4">
                <div className="flex flex-col gap-1">
                    <h3 className="font-medium">{t('header.templates')}</h3>
                    {eligible.length > 0 && (
                        <p className="text-muted-foreground text-sm">{t('header.templates_description')}</p>
                    )}
                </div>
                {eligible.length === 0 ? (
                    <NoTitleProperty properties={properties} untitledText={untitledText} />
                ) : (
                    <>
                        <div className="flex flex-wrap items-center gap-3">
                            <span id="subtitle-position" className="text-sm font-medium">
                                {t('header.subtitle_position')}
                            </span>
                            <SegmentedControl<ItemHeader['subtitle_position']>
                                value={value.subtitle_position}
                                onValueChange={(position) =>
                                    position && onChange({ ...value, subtitle_position: position })
                                }
                                aria-labelledby="subtitle-position"
                            >
                                <SegmentedControlItem value="below">{t('header.below')}</SegmentedControlItem>
                                <SegmentedControlItem value="above">{t('header.above')}</SegmentedControlItem>
                            </SegmentedControl>
                        </div>
                        {templates.length === 0 && (
                            <Alert>
                                <InfoIcon />
                                <AlertDescription>
                                    {t('header.no_templates', { untitled: untitledText })}
                                </AlertDescription>
                            </Alert>
                        )}
                        <DragDropProvider
                            onDragEnd={(event) => {
                                if (!event.canceled) setTemplates(reorder(templates, ({ key }) => key, event));
                            }}
                        >
                            <ol className="flex flex-col gap-4">
                                {templates.map((template, index) => (
                                    <HeaderTemplateCard
                                        key={template.key}
                                        template={template}
                                        index={index}
                                        sortable={templates.length > 1}
                                        above={above}
                                        properties={properties}
                                        samples={samples}
                                        errors={templateErrors(errors, index)}
                                        canAdd={templates.length < maxTemplates}
                                        onChange={(changed) => replace(index, changed)}
                                        onGenerate={() =>
                                            setTemplates(insertFallbacks(templates, index, properties, keyed))
                                        }
                                        onDuplicate={() => insertAfter(index, keyed(template))}
                                        onDelete={() =>
                                            setTemplates(templates.filter((_, position) => position !== index))
                                        }
                                    />
                                ))}
                            </ol>
                        </DragDropProvider>
                        {lastNeeds.length > 0 && (
                            <Alert>
                                <TriangleAlertIcon />
                                <AlertDescription>
                                    {t('header.untitled_hint', {
                                        untitled: untitledText,
                                        properties: t.list(lastNeeds.map(labelOf)),
                                    })}
                                </AlertDescription>
                            </Alert>
                        )}
                    </>
                )}
                <FieldError>{t.message(errors['header.templates'] ?? errors['header.subtitle_position'])}</FieldError>
                <Button
                    type="button"
                    variant="outline"
                    className="self-start"
                    disabled={eligible.length === 0 || templates.length >= maxTemplates}
                    onClick={() => setTemplates([...templates, keyed({ title: [], subtitle: [] })])}
                >
                    <PlusIcon />
                    {t('header.add_template')}
                </Button>
            </section>
        </div>
    );
}

/** The errors of one template, by their path under it, like `title` or `subtitle.0.prefix`. */
function templateErrors(errors: Partial<Record<string, string>>, index: number): Record<string, string> {
    const prefix = `header.templates.${index}.`;

    return Object.fromEntries(
        Object.entries(errors).flatMap(([path, message]) =>
            path.startsWith(prefix) && message ? [[path.slice(prefix.length), message]] : [],
        ),
    );
}

/** Says why there is no template, naming the properties by kind: “Read, Signed (yes/no) and Notes (long text)”. */
function NoTitleProperty({ properties, untitledText }: { properties: HeaderProperty[]; untitledText: string }) {
    const t = useTranslation();
    const kinds = [...new Set(properties.map(({ kind }) => kind))];
    const groups = kinds.map((kind) => {
        const labels = properties.filter((property) => property.kind === kind).map((property) => property.label);

        return `${labels.join(', ')} (${t(kindOf(kind).label).toLocaleLowerCase()})`;
    });

    return (
        <Alert>
            <InfoIcon />
            <AlertDescription>
                {t('header.no_title_property', { properties: t.list(groups), untitled: untitledText })}
            </AlertDescription>
        </Alert>
    );
}
