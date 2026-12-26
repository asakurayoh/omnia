import type { ReactNode } from 'react';

import { modeLabels } from '@/components/filters/filter-field';
import { numberFilters } from '@/components/filters/range-fields';
import { genders } from '@/components/types/type-name-fields';
import { propertyKinds } from '@/components/types/property-dialog';
import { limitLabels, textFormats } from '@/components/types/rules-fields';
import { actionOf, type ImageEvent, isImageEvent } from '@/components/activity-log/action';
import { diffEntities, diffText, type NamedEntity, type Part, replaced } from '@/components/activity-log/diff';
import { entityName, linksText } from '@/lib/entity-links';
import { datePrecisions, showDate } from '@/lib/dates';
import { locales, type Locale, type Translate, type TranslationKey } from '@/lib/i18n';
import { readLink } from '@/lib/item-values';
import { filterableByDefault } from '@/lib/property-filters';
import { startsWithVowel } from '@/lib/text';
import { themes } from '@/lib/theme';
import { addressText, isWebAddress } from '@/lib/web-address';
import type { ActivityChanges, ActivityEntry, LinkValue, LoggedChange, PropertyKind, StoredLink } from '@/types';

const fieldLabels: Record<string, TranslationKey> = {
    name: 'profile.name',
    provider: 'activity.field_provider',
    provider_id: 'activity.field_provider_id',
    theme: 'theme.label',
    picture: 'profile.picture',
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
    linked_item_types: 'properties.linked_item_types',
    two_way: 'properties.two_way',
    other_label: 'properties.other_label',
    link_value: 'activity.field_link_value',
    rules: 'activity.field_rules',
    ...limitLabels,
    precision: 'properties.precision',
    filterable: 'properties.filterable',
    default_filter: 'properties.default_filter',
    sortable: 'properties.sortable',
    allows_image: 'entity_types.allows_image',
    has_page: 'entity_types.has_page',
    locale: 'setup.language',
    google_client_id: 'activity.field_google_client_id',
    google_domain: 'settings.domain',
    assistants_enabled: 'assistants.title',
};

const valueLabels: Record<string, Record<string, TranslationKey>> = {
    gender: Object.fromEntries(genders.map(({ gender, label }) => [gender, label])),
    kind: Object.fromEntries(propertyKinds.map(({ kind, label }) => [kind, label])),
    format: Object.fromEntries(textFormats.map(({ format, label }) => [format, label])),
    precision: Object.fromEntries(datePrecisions.map((precision) => [precision, `dates.${precision}` as const])),
    default_filter: Object.fromEntries(numberFilters.map(({ mode }) => [mode, modeLabels[mode]])),
    picture: { icon: 'profile.icon', gravatar: 'profile.gravatar', image: 'profile.image' },
    theme: Object.fromEntries(themes.map(({ theme, label }) => [theme, label])),
};

/** The sentences that aren't about something added, edited or deleted, by subject type, or by log without a subject. */
const sentences: Record<string, TranslationKey> = {
    'item_types.reordered': 'activity.item_types_reordered',
    'item_type.properties_reordered': 'activity.properties_reordered',
    'item_type.shared_property_added': 'activity.added',
    'item_type.shared_property_removed': 'activity.removed',
    'shared_property.unshared': 'activity.unshared',
    'entity.merged': 'activity.merged',
    'entity_types.reordered': 'activity.entity_types_reordered',
    'entity_type.properties_reordered': 'activity.properties_reordered',
    'setting.updated': 'activity.settings_updated',
    'user.updated': 'activity.user_updated',
    'user.email_change_requested': 'activity.email_change_requested',
    'user.email_change_cancelled': 'activity.email_change_cancelled',
    'user.email_change_confirmed': 'activity.email_change_confirmed',
    'user.email_change_reverted': 'activity.email_change_reverted',
    'user.email_replaced': 'activity.email_replaced',
    'security.signed_in': 'activity.signed_in',
    'security.signed_out': 'activity.signed_out',
    'security.assistant_connected': 'activity.assistant_connected',
    'security.assistant_disconnected': 'activity.assistant_disconnected',
};

/** Why an assistant was disconnected, when its user didn't ask. */
const disconnectionReasons: Record<string, TranslationKey> = {
    token_reused: 'activity.assistant_token_reused',
    unused: 'activity.assistant_unused',
};

/** An item, an entity or a property is added; what defines them, and a user, is created. */
const verbs: Record<string, TranslationKey> = {
    created: 'activity.added',
    updated: 'activity.edited',
    deleted: 'activity.deleted',
};

/** The tag after a type or a user. That of an item, an entity or a property says more. */
const subjectTags: Record<string, TranslationKey> = {
    item_type: 'activity.tag_item_type',
    entity_type: 'activity.tag_entity_type',
    shared_property: 'activity.tag_shared_property',
    user: 'activity.tag_user',
};

const signInMethods: Record<string, TranslationKey> = {
    code: 'activity.with_code',
    google: 'activity.with_google',
};

function properties(entry: LoggedChange): Record<string, unknown> {
    return Array.isArray(entry.properties) ? {} : entry.properties;
}

/** Whether the entry is about an item or an entity. */
function isRecord({ subject_type }: LoggedChange): boolean {
    return subject_type === 'item' || subject_type === 'entity';
}

function record(value: unknown): Record<string, unknown> {
    return value && typeof value === 'object' && !Array.isArray(value) ? (value as Record<string, unknown>) : {};
}

function changesOf(entry: LoggedChange): ActivityChanges {
    return Array.isArray(entry.changes) ? {} : entry.changes;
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

/** The title of the entity merged into the one of the entry. */
export function mergedTitle(entry: LoggedChange, t: Translate): string {
    return entityTitle(properties(entry).merged, t);
}

/** The names of the types that exist, by id, to tell which one a property belongs to. */
export type TypeNames = { itemTypes: Map<string, string>; entityTypes: Map<string, string> };

/** What an item, an entity or anything else is called in its sentence, in bold unless the entry doesn't name it. */
function subjectName(entry: ActivityEntry, t: Translate): ReactNode {
    const props = properties(entry);
    // An entry recorded before the titles were kept has none, not even an empty one.
    if (isRecord(entry) && !('title' in props)) {
        return t(entry.subject_type === 'item' ? 'activity.an_item' : 'activity.an_entity');
    }
    const name = isRecord(entry) ? entityTitle(props, t) : props.name;

    return <Name>{typeof name === 'string' ? name : ''}</Name>;
}

function Name({ children }: { children: string }) {
    return <strong className="font-semibold">{children}</strong>;
}

/** What the tag after the sentence says, if any: the type of an item or an entity, what a property belongs to… */
export function tagOf(entry: ActivityEntry, t: Translate, { itemTypes, entityTypes }: TypeNames): string | undefined {
    const props = properties(entry);
    if (entry.log === 'security' && entry.event === 'signed_in') {
        const method = signInMethods[String(props.method)];

        return method && t(method);
    }
    // The entry is about the type that gets or loses it.
    if (entry.event === 'shared_property_added' || entry.event === 'shared_property_removed') {
        const type = itemTypes.get(String(props.item_type_id));

        return type ? t('activity.tag_shared_property_of', { name: type }) : t('activity.tag_shared_property');
    }
    if (entry.event === 'unshared') return t('activity.tag_shared_property');
    if (isRecord(entry)) return typeof props.singular === 'string' ? props.singular : undefined;
    if (!entry.event || !(entry.event in verbs) || !entry.subject_type) return undefined;
    if (entry.subject_type === 'item_type_property' || entry.subject_type === 'entity_type_property') {
        const type = itemTypes.get(String(props.item_type_id)) ?? entityTypes.get(String(props.entity_type_id));

        return type ? t('activity.tag_property_of', { name: type }) : t('activity.tag_property');
    }
    if (entry.subject_type === 'user' && entry.event === 'updated') return undefined;

    return subjectTags[entry.subject_type] && t(subjectTags[entry.subject_type]);
}

/** What happened, as a sentence that starts with `author`, like “Demo User added **Dune**”. */
export function sentenceOf(entry: ActivityEntry, author: string, t: Translate): ReactNode {
    const { subject_type: subject, log, event } = entry;
    const special = sentences[`${subject ?? log}.${event}`];
    const isDefined = event === 'created' && subject !== null && subject in subjectTags;
    const key = special ?? (subject && event ? (isDefined ? 'activity.created' : verbs[event]) : undefined);
    if (!key) {
        return t('activity.unknown', { author, what: [log, event].filter(Boolean).join(' – ') });
    }

    return t.rich(key, {
        author,
        name: subjectName(entry, t),
        merged: <Name>{mergedTitle(entry, t)}</Name>,
        settings: <Name>{t('activity.the_settings')}</Name>,
    });
}

/** How many images a gallery gained and lost. */
export type GalleryCounts = { added: number; removed: number };

/** What changed in one field: its old and new values, or what happened to the image or to those of a gallery. */
export type FieldChange = { key: string; label: string } & (
    | { parts: Part[] }
    | { image: ImageEvent }
    | { gallery: GalleryCounts }
);

/** What is under the sentence: the values that changed, then what else the entry recorded. */
export function details(
    entry: LoggedChange,
    t: Translate,
    { itemTypes, entityTypes }: TypeNames,
): { changes: FieldChange[]; notes: string[] } {
    const props = properties(entry);
    const { old = {}, attributes = {} } = changesOf(entry);
    const changes: FieldChange[] = [];
    const notes: string[] = [];
    const isCreation = actionOf(entry.event) === 'added';
    const isDeletion = actionOf(entry.event) === 'deleted';
    const push = (key: string, label: string, parts: Part[]) => {
        if (parts.length > 0) changes.push({ key, label, parts });
    };

    const value = (field: string, raw: unknown): string => {
        // Whether it's shared says enough: the other properties of the shared one have entries of their own.
        if (field === 'shared_property_id') return t(raw ? 'common.yes' : 'common.no');
        if (raw === null || raw === undefined) return '';
        if (isWebAddress(raw)) return addressText(raw);
        if (typeof raw === 'boolean') {
            return t(raw ? 'common.yes' : 'common.no');
        }
        if (field === 'locale' && typeof raw === 'string' && raw in locales) {
            return locales[raw as Locale];
        }
        if ((field === 'entity_type_id' || field === 'linked_entity_type_id') && typeof raw === 'string') {
            return entityTypes.get(raw) ?? t('activity.deleted_entity_type');
        }
        if (field === 'linked_item_types') {
            return raw === 'all'
                ? t('properties.all_item_types')
                : (raw as string[]).map((id) => itemTypes.get(id) ?? t('activity.deleted_entity_type')).join(', ');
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

    /** The entities of a property as a card shows them, each once, with the names they had. */
    const entitiesOf = (property: string, raw: unknown): NamedEntity[] => {
        const links = (Array.isArray(raw) ? raw : []) as StoredLink[];
        const linkValue = record(props.link_values)[property] as LinkValue | undefined;
        const nameOf = (id: string) => entityTitle(record(props.entities)[id], t);

        return [...new Set(links.map((link) => readLink(link).entity))].map((id) => {
            const own = links.filter((link) => readLink(link).entity === id);

            return { id, text: linksText(own, null, nameOf, t.locale, linkValue) };
        });
    };

    /** The change of a value of an item or an entity, from its old one, if any, to its new one, if any. */
    const itemChange = (property: string, before: unknown, after: unknown): Part[] => {
        if (Array.isArray(before) || Array.isArray(after)) {
            const parts = diffEntities(entitiesOf(property, before), entitiesOf(property, after));
            const isReordered = parts.every(({ type }) => type === 'same');

            return isReordered ? [...parts, { type: 'same', text: ` ${t('activity.new_order')}` }] : parts;
        }
        if (Array.isArray(props.dates) && props.dates.includes(property)) {
            const inWords = (date: unknown) => (typeof date === 'string' ? showDate(date, t.locale) : '');

            return replaced(inWords(before), inWords(after));
        }
        const [oldText, newText] = [value('', before), value('', after)];
        const areTexts = typeof before === 'string' && typeof after === 'string';

        return areTexts ? diffText(oldText, newText) : replaced(oldText, newText);
    };

    if ((isCreation && isRecord(entry)) || (!isCreation && !isDeletion)) {
        for (const field of Object.keys(attributes)) {
            // A header, a sort title, a layout and the rules are whole structures: the entry says they changed rather
            // than dumping them.
            if (field === 'header') {
                notes.push(t('activity.header_changed'));
                continue;
            }
            if (field === 'sort_title') {
                notes.push(t('activity.sort_title_changed'));
                continue;
            }
            if (field === 'layout') {
                notes.push(t('activity.layout_changed'));
                continue;
            }
            if (field === 'validation') {
                notes.push(t('activity.validation_changed'));
                continue;
            }
            // Another image comes with an area of its own, which says nothing more.
            if (field === 'image_crop') {
                if (!isImageEvent(props.image)) notes.push(t('activity.visible_area_changed'));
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
                    push(id, typeof labels[id] === 'string' ? labels[id] : id, itemChange(id, before[id], after[id]));
                }
                continue;
            }
            push(
                field,
                fieldLabels[field] ? t(fieldLabels[field]) : field,
                replaced(value(field, old[field]), value(field, attributes[field])),
            );
        }
    }

    // The links to other items, on both sides of a two-way one, by the titles they had.
    if (!isDeletion) {
        const itemsOf = (ids: unknown): NamedEntity[] =>
            (Array.isArray(ids) ? ids : []).map((id: string) => ({
                id,
                text: entityTitle(record(props.items)[id], t),
            }));

        for (const [field, change] of Object.entries(record(props.links))) {
            const label = record(props.labels)[field];
            const { old: before, new: after } = record(change);
            const parts = diffEntities(itemsOf(before), itemsOf(after));
            const isReordered = parts.every(({ type }) => type === 'same');
            push(
                field,
                typeof label === 'string' ? label : field,
                isReordered ? [...parts, { type: 'same', text: ` ${t('activity.new_order')}` }] : parts,
            );
        }
    }
    for (const [id, counts] of Object.entries(record(props.galleries))) {
        const label = record(props.labels)[id];
        const { added, removed } = record(counts);
        changes.push({
            key: id,
            label: typeof label === 'string' ? label : id,
            gallery: { added: Number(added), removed: Number(removed) },
        });
    }
    if (isImageEvent(props.image)) {
        changes.push({ key: 'image', label: t('activity.field_image'), image: props.image });
    }
    if (typeof props.old_email === 'string' && typeof props.new_email === 'string') {
        push('email', t('common.email'), replaced(props.old_email, props.new_email));
    }

    // Those of the entities of a type that no longer allows one.
    if (typeof props.images === 'number') {
        notes.push(t(`activity.images_deleted_${props.images === 1 ? 'one' : 'other'}`, { count: props.images }));
    }

    // Those that a merge made name the entity kept.
    for (const [key, count] of [
        ['items_changed', props.items_changed],
        ['entities_changed', props.entities_changed],
    ] as const) {
        if (typeof count === 'number' && count > 0) {
            notes.push(t(`activity.${key}_${count === 1 ? 'one' : 'other'}`, { count }));
        }
    }

    // Those that the entities of a property no longer have.
    if (typeof props.values_deleted === 'number') {
        const key = entry.subject_type === 'entity_type_property' ? 'entity_values_deleted' : 'values_deleted';
        notes.push(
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
            notes.push(
                t('activity.field_value', { field: t(fieldLabels[field]), value: value(field, property[field]) }),
            );
        }
    }

    if (property.kind === 'item') {
        const fields = property.two_way
            ? ['linked_item_types', 'two_way', ...(property.other_label ? ['other_label'] : [])]
            : ['linked_item_types', 'multiple'];
        for (const field of fields) {
            notes.push(
                t('activity.field_value', { field: t(fieldLabels[field]), value: value(field, property[field]) }),
            );
        }
    }

    if (property.rules) {
        notes.push(t('activity.field_value', { field: t(fieldLabels.rules), value: value('rules', property.rules) }));
    }

    // Only when they aren't the usual ones. An older entry doesn't say whether the property was filterable.
    if (
        typeof property.filterable === 'boolean' &&
        property.filterable !== filterableByDefault(property.kind as PropertyKind)
    ) {
        notes.push(
            t('activity.field_value', {
                field: t(fieldLabels.filterable),
                value: value('filterable', property.filterable),
            }),
        );
    }
    if (property.default_filter === 'between') {
        notes.push(
            t('activity.field_value', {
                field: t(fieldLabels.default_filter),
                value: value('default_filter', property.default_filter),
            }),
        );
    }

    if (property.sortable === true) {
        notes.push(
            t('activity.field_value', { field: t(fieldLabels.sortable), value: value('sortable', property.sortable) }),
        );
    }

    // The types whose property is now their own.
    if (Array.isArray(props.item_types)) {
        notes.push(t('activity.of_item_types', { names: props.item_types.join(', ') }));
    }

    if (['email_change_confirmed', 'email_change_reverted', 'email_replaced'].includes(entry.event ?? '')) {
        notes.push(t('activity.signed_out_everywhere'));
    }
    if (props.google_unlinked) {
        notes.push(t('activity.google_unlinked'));
    }

    if (props.google_secret_changed) {
        notes.push(t('activity.google_secret_changed'));
    }

    if (entry.subject_type === 'item_type' && isDeletion && typeof props.items === 'number' && props.items > 0) {
        notes.push(t('activity.items_deleted', { count: props.items }));
    }
    if (
        entry.subject_type === 'entity_type' &&
        isDeletion &&
        typeof props.entities === 'number' &&
        props.entities > 0
    ) {
        notes.push(t('activity.entities_deleted', { count: props.entities }));
    }

    if (entry.event === 'assistant_connected') {
        notes.push(t(props.can_write ? 'assistants.read_write' : 'assistants.read_only'));
    }
    const reason = disconnectionReasons[String(props.reason)];
    if (reason) notes.push(t(reason));
    if (typeof props.user === 'string') notes.push(t('activity.assistant_account', { name: props.user }));
    if (typeof props.assistant === 'string') {
        const key = startsWithVowel(props.assistant, t.locale) ? 'activity.through_vowel' : 'activity.through';
        notes.push(t(key, { name: props.assistant }));
    }

    if (typeof props.email === 'string') {
        notes.push(props.email);
    }
    if (typeof props.ip === 'string') {
        notes.push(t('activity.ip', { ip: props.ip }));
    }

    return { changes, notes };
}
