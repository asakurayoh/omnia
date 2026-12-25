import { DragDropProvider } from '@dnd-kit/react';
import { EyeIcon, InfoIcon, PlusIcon, TriangleAlertIcon } from 'lucide-react';
import { useState } from 'react';

import { HeaderPreviewDialog } from '@/components/types/header-preview';
import { HeaderTemplateCard } from '@/components/types/header-template';
import { kindOf } from '@/components/types/property-dialog';
import { useTypeFamily } from '@/components/types/type-family';
import { Alert, AlertDescription } from '@/components/ui/alert';
import { Button } from '@/components/ui/button';
import { FieldError } from '@/components/ui/field';
import { SegmentedControl, SegmentedControlItem } from '@/components/ui/segmented-control';
import { useEscapeCancelsDrag } from '@/hooks/use-escape-cancels-drag';
import { useFormats } from '@/hooks/use-formats';
import { useTranslation } from '@/lib/i18n';
import {
    entriesOf,
    type HeaderProperty,
    insertFallbacks,
    fitsHeader,
    maxTemplates,
    optionalEntries,
    untitled,
} from '@/lib/item-header';
import { reorder } from '@/lib/reorder';
import { sampleTitleValues } from '@/lib/sample-values';
import { slugsByKey } from '@/lib/slug';
import type { TypeHeader, HeaderTemplate } from '@/types';

/** A template in a form: `key` tells the cards apart, even two identical ones. */
export type TemplateDraft = HeaderTemplate & { key: string };

/** A header in a form, its properties referenced by the keys of the form's properties. */
export type HeaderDraft = Omit<TypeHeader, 'templates'> & { templates: TemplateDraft[] };

export function keyed(template: HeaderTemplate): TemplateDraft {
    return { ...template, key: crypto.randomUUID() };
}

/** The header as the server expects it: no keys, and each property by its slug; the fields of entities keep their ids. */
export function headerFields(draft: HeaderDraft, properties: { key: string; slug: string }[]): TypeHeader {
    const slugs = slugsByKey(properties);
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

/** The header without the templates that have no property: saving leaves them out, and the errors count the others. */
export function withoutEmptyTemplates(draft: HeaderDraft): HeaderDraft {
    return { ...draft, templates: draft.templates.filter((template) => entriesOf(template).length > 0) };
}

/** Checks what the browser can before sending: a template if anything can be a title, and a title in each. */
export function headerErrors(draft: HeaderDraft, properties: HeaderProperty[]): Record<string, string> {
    const errors: Record<string, string> = {};

    if (draft.templates.length === 0 && properties.some(fitsHeader)) {
        errors['header.templates'] = 'errors.header_templates_required';
    }
    draft.templates.forEach((template, index) => {
        if (template.title.length === 0) errors[`header.templates.${index}.title`] = 'errors.header_title_required';
    });

    return errors;
}

type Props = {
    value: HeaderDraft;
    onChange: (value: HeaderDraft) => void;
    properties: HeaderProperty[];
    /** The type's singular name, for “Untitled book”. */
    singular: string;
    /** The form's errors; those under `header` are shown. */
    errors: Partial<Record<string, string>>;
};

/** Step 3 of the wizard: the templates that give an item or an entity its title and subtitle, and their preview. */
export function HeaderEditor({ value, onChange, properties, singular, errors }: Props) {
    const t = useTranslation();
    const { texts, examples, links } = useTypeFamily();
    const [previewing, setPreviewing] = useState(false);
    const [emptied, setEmptied] = useState<string[]>([]);
    const [dragging, setDragging] = useState(false);
    useEscapeCancelsDrag(dragging);
    const { templates } = value;
    const above = value.subtitle_position === 'above';
    const formats = useFormats();
    const samples = sampleTitleValues(properties, examples, formats, links?.entityTypes);
    const untitledText = untitled(singular, t);
    const eligible = properties.filter(fitsHeader);

    const last = templates.at(-1);
    const lastNeeds = last ? optionalEntries(last, properties).map(({ property }) => property) : [];
    const labelOf = (key: string) => properties.find((property) => property.key === key)?.label ?? key;

    const setTemplates = (changed: TemplateDraft[]) => onChange({ ...value, templates: changed });
    const replace = (index: number, template: TemplateDraft) =>
        setTemplates(templates.map((existing, position) => (position === index ? template : existing)));
    const insertAfter = (index: number, template: TemplateDraft) =>
        setTemplates([...templates.slice(0, index + 1), template, ...templates.slice(index + 1)]);

    return (
        <section className="flex flex-col gap-2.5">
            <div className="flex items-start justify-between gap-3">
                <div className="flex flex-col gap-1">
                    <h3 className="font-medium">{t('header.templates')}</h3>
                    {eligible.length > 0 && (
                        <p className="text-muted-foreground text-sm">{t('header.templates_description')}</p>
                    )}
                </div>
                <Button type="button" variant="outline" size="sm" onClick={() => setPreviewing(true)}>
                    <EyeIcon />
                    {t('header.preview')}
                </Button>
            </div>
            {eligible.length === 0 ? (
                <NoTitleProperty properties={properties} untitledText={untitledText} />
            ) : (
                <>
                    <div className="flex flex-wrap items-center gap-3">
                        <span id="subtitle-position" className="text-sm font-medium">
                            {t('header.subtitle_position')}
                        </span>
                        <SegmentedControl<TypeHeader['subtitle_position']>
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
                                {t(`${texts}.header_no_templates`, { untitled: untitledText })}
                            </AlertDescription>
                        </Alert>
                    )}
                    <DragDropProvider
                        onDragStart={() => setDragging(true)}
                        onDragEnd={(event) => {
                            setDragging(false);
                            if (!event.canceled) setTemplates(reorder(templates, ({ key }) => key, event));
                        }}
                    >
                        <ol className="flex flex-col gap-2.5">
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
                                    onDelete={() => setTemplates(templates.filter((_, position) => position !== index))}
                                />
                            ))}
                        </ol>
                    </DragDropProvider>
                    {lastNeeds.length > 0 && (
                        <Alert>
                            <TriangleAlertIcon />
                            <AlertDescription>
                                {t(`${texts}.header_untitled_hint`, {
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
            <HeaderPreviewDialog
                open={previewing}
                onOpenChange={setPreviewing}
                templates={templates}
                above={above}
                properties={properties}
                samples={samples}
                untitledText={untitledText}
                emptied={emptied}
                onEmptiedChange={setEmptied}
            />
        </section>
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
    const { texts } = useTypeFamily();
    const kinds = [...new Set(properties.map(({ kind }) => kind))];
    const groups = kinds.map((kind) => {
        const labels = properties.filter((property) => property.kind === kind).map((property) => property.label);

        return `${labels.join(', ')} (${t(kindOf(kind).label).toLocaleLowerCase()})`;
    });

    return (
        <Alert>
            <InfoIcon />
            <AlertDescription>
                {t(`${texts}.header_no_title_property`, { properties: t.list(groups), untitled: untitledText })}
            </AlertDescription>
        </Alert>
    );
}
