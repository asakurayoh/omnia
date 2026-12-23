import type { ReactNode } from 'react';

import { numberFilters } from '@/components/filters/range-filter';
import { genders } from '@/components/types/type-name-fields';
import { propertyKinds } from '@/components/types/property-dialog';
import { limitLabels, textFormats } from '@/components/types/rules-fields';
import { entityName, linksText } from '@/lib/entity-links';
import { locales, type Locale, type Translate, type TranslationKey } from '@/lib/i18n';
import { lowercaseName, nameForm } from '@/lib/text';
import { themes } from '@/lib/theme';
import { addressText, isWebAddress } from '@/lib/web-address';
import type { ActivityChanges, ActivityEntry, LinkValue } from '@/types';

const fieldLabels: Record<string, TranslationKey> = {
    name: 'profile.name',
    provider: 'activity.field_provider',
    provider_id: 'activity.field_provider_id',
    theme: 'theme.label',
    singular: 'types.singular',
    plural: 'types.plural',
    gender: 'activity.field_gender',
    slug: 'types.slug',
    label: 'properties.label',
    kind: 'properties.kind',
    required: 'properties.required',
    shared_property_id: 'shared_properties.badge',
    entity_type_id: 'properties.entity_type',
    // An entity type's property: `entity_type_id` is there the type it belongs to.
    linked_entity_type_id: 'properties.entity_type',
    multiple: 'properties.multiple',
    link_value: 'activity.field_link_value',
    rules: 'activity.field_rules',
    ...limitLabels,
    default_filter: 'properties.default_filter',
    allows_image: 'entity_types.allows_image',
    locale: 'setup.language',
    google_client_id: 'activity.field_google_client_id',
    google_domain: 'settings.domain',
};

const valueLabels: Record<string, Record<string, TranslationKey>> = {
    gender: Object.fromEntries(genders.map(({ gender, label }) => [gender, label])),
    kind: Object.fromEntries(propertyKinds.map(({ kind, label }) => [kind, label])),
    format: Object.fromEntries(textFormats.map(({ format, label }) => [format, label])),
    default_filter: Object.fromEntries(numberFilters.map(({ mode, label }) => [mode, label])),
    theme: Object.fromEntries(themes.map(({ theme, label }) => [theme, label])),
};

const sentences: Record<string, TranslationKey> = {
    'item_type.created': 'activity.item_type_created',
    'item_type.updated': 'activity.item_type_updated',
    'item_type.deleted': 'activity.item_type_deleted',
    'item_type_property.created': 'activity.property_created',
    'item_type_property.updated': 'activity.property_updated',
    'item_type_property.deleted': 'activity.property_deleted',
    'item_type.shared_property_added': 'activity.shared_property_added',
    'item_type.shared_property_removed': 'activity.shared_property_removed',
    'shared_property.created': 'activity.shared_property_created',
    'shared_property.updated': 'activity.shared_property_updated',
    'shared_property.deleted': 'activity.shared_property_deleted',
    'shared_property.unshared': 'activity.shared_property_unshared',
    'item_types.reordered': 'activity.item_types_reordered',
    'entity_type.created': 'activity.entity_type_created',
    'entity_type.updated': 'activity.entity_type_updated',
    'entity_type.deleted': 'activity.entity_type_deleted',
    'entity_type.properties_reordered': 'activity.properties_reordered',
    'entity_type_property.created': 'activity.property_created',
    'entity_type_property.updated': 'activity.property_updated',
    'entity_type_property.deleted': 'activity.property_deleted',
    'entity_types.reordered': 'activity.entity_types_reordered',
    'setting.updated': 'activity.settings_updated',
    'item_type.properties_reordered': 'activity.properties_reordered',
    'user.created': 'activity.user_created',
    'user.updated': 'activity.user_updated',
    'user.email_change_requested': 'activity.email_change_requested',
    'user.email_change_cancelled': 'activity.email_change_cancelled',
    'user.email_change_confirmed': 'activity.email_change_confirmed',
    'user.email_change_reverted': 'activity.email_change_reverted',
    'user.email_replaced': 'activity.email_replaced',
    'security.setup_completed': 'activity.setup_completed',
    'security.setup_token_generated': 'activity.setup_token_generated',
    'security.activity_log_cleared': 'activity.activity_log_cleared',
    'security.sign_in_refused': 'activity.sign_in_refused',
    'security.signed_out': 'activity.signed_out',
};

const signInMethods: Record<string, TranslationKey> = {
    code: 'activity.signed_in_code',
    google: 'activity.signed_in_google',
    dev_toolbar: 'activity.signed_in_dev_toolbar',
};

const imageEvents: Record<string, TranslationKey> = {
    added: 'activity.image_added',
    replaced: 'activity.image_replaced',
    removed: 'activity.image_removed',
};

const reasons: Record<string, TranslationKey> = {
    code_invalid: 'activity.reason_code_invalid',
    google_domain: 'activity.reason_google_domain',
    google_unknown: 'activity.reason_google_unknown',
};

function properties(entry: ActivityEntry): Record<string, unknown> {
    return Array.isArray(entry.properties) ? {} : entry.properties;
}

const recordEvents = ['created', 'updated', 'deleted'] as const;

function isRecordEvent(event: string | null): event is (typeof recordEvents)[number] {
    return recordEvents.some((recordEvent) => recordEvent === event);
}

/** Whether the entry is about an item or an entity, whose sentence names its type. */
function isRecord({ subject_type }: ActivityEntry): boolean {
    return subject_type === 'item' || subject_type === 'entity';
}

function record(value: unknown): Record<string, unknown> {
    return value && typeof value === 'object' && !Array.isArray(value) ? (value as Record<string, unknown>) : {};
}

function changes(entry: ActivityEntry): ActivityChanges {
    return Array.isArray(entry.changes) ? {} : entry.changes;
}

/** What happened, as a sentence naming its subject, like “Created the item type **Books**”. */
export function describe(entry: ActivityEntry, t: Translate): ReactNode {
    const props = properties(entry);

    if (entry.log === 'security' && entry.event === 'signed_in') {
        return t(signInMethods[String(props.method)] ?? 'activity.signed_in_code');
    }

    // “Added a book”: an item or an entity is named by its type, which the entry keeps in case the type is gone.
    if (isRecord(entry) && isRecordEvent(entry.event)) {
        const gender = props.gender === 'feminine' ? 'feminine' : 'masculine';
        const singular = typeof props.singular === 'string' ? lowercaseName(props.singular.trim()) : '';

        return t(`activity.item_${entry.event}_${nameForm(singular, gender, t.locale)}`, { name: singular });
    }

    const key = sentences[`${entry.subject_type ?? entry.log}.${entry.event}`];
    if (!key) {
        return [entry.log, entry.event].filter(Boolean).join(' – ');
    }

    return t.rich(key, {
        name: <strong className="font-semibold">{typeof props.name === 'string' ? props.name : ''}</strong>,
    });
}

/** The title an entity had when the entry was recorded, or “Untitled author”. */
function entityTitle(entity: unknown, t: Translate): string {
    const { title, singular } = record(entity);

    return entityName(
        { singular: typeof singular === 'string' ? singular : '' },
        typeof title === 'string' ? title : null,
        t,
    );
}

/** The names of the types that exist, by id, to tell which one a property belongs to. */
export type TypeNames = { itemTypes: Map<string, string>; entityTypes: Map<string, string> };

/** The lines under the sentence: the values that changed, and what else the entry recorded. */
export function details(entry: ActivityEntry, t: Translate, { itemTypes, entityTypes }: TypeNames): string[] {
    const props = properties(entry);
    const { old = {}, attributes = {} } = changes(entry);
    const lines: string[] = [];
    // A type that starts or stops using a shared property gets or loses one of its own.
    const isCreation = entry.event === 'created' || entry.event === 'shared_property_added';
    const isDeletion = entry.event === 'deleted' || entry.event === 'shared_property_removed';

    const value = (field: string, raw: unknown): string => {
        // Whether it's shared says enough: the other properties of the shared one have entries of their own.
        if (field === 'shared_property_id') {
            return t(raw ? 'common.yes' : 'common.no');
        }
        if (raw === null || raw === undefined || raw === '') {
            return t('activity.empty_value');
        }
        if (typeof raw === 'boolean') {
            return t(raw ? 'common.yes' : 'common.no');
        }
        if (field === 'locale' && typeof raw === 'string' && raw in locales) {
            return locales[raw as Locale];
        }
        if ((field === 'entity_type_id' || field === 'linked_entity_type_id') && typeof raw === 'string') {
            return entityTypes.get(raw) ?? t('activity.deleted_entity_type');
        }
        if (field === 'link_value') {
            // “Role (Entity: Characters, Required)”.
            const { label, kind, entity_type_id: entityType, required, rules } = record(raw);
            const what = [
                entityType
                    ? t('activity.field_value', {
                          field: value('kind', kind),
                          value: value('entity_type_id', entityType),
                      })
                    : value('kind', kind),
                ...(rules ? [value('rules', rules)] : []),
                ...(required ? [t('properties.required')] : []),
            ];

            return `${String(label)} (${what.join(', ')})`;
        }
        if (field === 'rules') {
            // “ISBN”, or “Minimum: 1450, Maximum: 2100”.
            return Object.entries(record(raw))
                .map(([name, rule]) =>
                    name === 'format'
                        ? value(name, rule)
                        : t('activity.field_value', { field: t(fieldLabels[name]), value: value(name, rule) }),
                )
                .join(', ');
        }
        const text = typeof raw === 'string' ? raw : JSON.stringify(raw);
        const label = valueLabels[field]?.[text];

        return label ? t(label) : text;
    };

    /** The value of an item or an entity: its entities as its card shows them, with the names they had. */
    const itemValue = (property: string, raw: unknown): string => {
        if (isWebAddress(raw)) return addressText(raw);
        if (!Array.isArray(raw)) return value('', raw);
        const linkValue = record(props.link_values)[property] as LinkValue | undefined;

        return linksText(raw, null, (id) => entityTitle(record(props.entities)[id], t), linkValue);
    };

    if (!isCreation && !isDeletion) {
        for (const field of Object.keys(attributes)) {
            // A header and a layout are whole structures: the entry says they changed rather than dumping them.
            if (field === 'header') {
                lines.push(t('activity.header_changed'));
                continue;
            }
            if (field === 'layout') {
                lines.push(t('activity.layout_changed'));
                continue;
            }
            // The values of an item or an entity are keyed by property id: one line per property that changed, with its
            // label.
            if (field === 'values') {
                const labels = record(props.labels);
                const before = record(old.values);
                const after = record(attributes.values);
                const ids = new Set([...Object.keys(labels), ...Object.keys(before), ...Object.keys(after)]);

                for (const id of ids) {
                    // The server compares too, but a list of entities is another one each time.
                    if (JSON.stringify(before[id]) === JSON.stringify(after[id])) continue;
                    lines.push(
                        t('activity.change', {
                            field: typeof labels[id] === 'string' ? labels[id] : id,
                            old: itemValue(id, before[id]),
                            new: itemValue(id, after[id]),
                        }),
                    );
                }
                continue;
            }
            const name = fieldLabels[field] ? t(fieldLabels[field]) : field;
            lines.push(
                t('activity.change', {
                    field: name,
                    old: value(field, old[field]),
                    new: value(field, attributes[field]),
                }),
            );
        }
    }

    if (typeof props.image === 'string' && imageEvents[props.image]) {
        lines.push(t(imageEvents[props.image]));
    }
    // Those of the entities of a type that no longer allows one.
    if (typeof props.images === 'number') {
        lines.push(t(`activity.images_deleted_${props.images === 1 ? 'one' : 'other'}`, { count: props.images }));
    }

    // Those that the entities of a property no longer have.
    if (typeof props.values_deleted === 'number') {
        const key = entry.subject_type === 'entity_type_property' ? 'entity_values_deleted' : 'values_deleted';
        lines.push(
            t(`activity.${key}_${props.values_deleted === 1 ? 'one' : 'other'}`, {
                count: props.values_deleted,
            }),
        );
    }

    // What a property that links to entities was, once added or deleted.
    const property = isCreation ? attributes : isDeletion ? old : {};
    if (property.kind === 'entity') {
        const linked = 'linked_entity_type_id' in property ? 'linked_entity_type_id' : 'entity_type_id';
        for (const field of [linked, 'multiple', ...(property.link_value ? ['link_value'] : [])]) {
            lines.push(
                t('activity.field_value', { field: t(fieldLabels[field]), value: value(field, property[field]) }),
            );
        }
    }

    if (property.rules) {
        lines.push(t('activity.field_value', { field: t(fieldLabels.rules), value: value('rules', property.rules) }));
    }

    // Only when it isn't the usual one.
    if (property.default_filter === 'between') {
        lines.push(
            t('activity.field_value', {
                field: t(fieldLabels.default_filter),
                value: value('default_filter', property.default_filter),
            }),
        );
    }

    // The types whose property is now their own.
    if (Array.isArray(props.item_types)) {
        lines.push(t('activity.of_item_types', { names: props.item_types.join(', ') }));
    }

    if (typeof props.old_email === 'string' && typeof props.new_email === 'string') {
        lines.push(t('activity.change', { field: t('common.email'), old: props.old_email, new: props.new_email }));
    }
    if (['email_change_confirmed', 'email_change_reverted', 'email_replaced'].includes(entry.event ?? '')) {
        lines.push(t('activity.signed_out_everywhere'));
    }
    if (props.google_unlinked) {
        lines.push(t('activity.google_unlinked'));
    }

    if (props.google_secret_changed) {
        lines.push(t('activity.google_secret_changed'));
    }

    const itemType = typeof props.item_type_id === 'string' ? itemTypes.get(props.item_type_id) : undefined;
    if (itemType && !isRecord(entry)) {
        lines.push(t('activity.of_item_type', { name: itemType }));
    }
    const entityType = typeof props.entity_type_id === 'string' ? entityTypes.get(props.entity_type_id) : undefined;
    if (entityType && !isRecord(entry)) {
        lines.push(t('activity.of_entity_type', { name: entityType }));
    }

    if (entry.subject_type === 'item_type' && isDeletion && typeof props.items === 'number' && props.items > 0) {
        lines.push(t('activity.items_deleted', { count: props.items }));
    }
    if (
        entry.subject_type === 'entity_type' &&
        isDeletion &&
        typeof props.entities === 'number' &&
        props.entities > 0
    ) {
        lines.push(t('activity.entities_deleted', { count: props.entities }));
    }

    if (typeof props.email === 'string') {
        lines.push(props.email);
    }
    if (typeof props.reason === 'string' && reasons[props.reason]) {
        lines.push(t(reasons[props.reason]));
    }
    if (typeof props.ip === 'string') {
        lines.push(t('activity.ip', { ip: props.ip }));
    }

    return lines;
}
