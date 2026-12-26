import { Head } from '@inertiajs/react';
import { HistoryIcon } from 'lucide-react';
import { useId } from 'react';

import { sentenceOf, tagOf } from '@/components/activity-log/activity-entry';
import { authorName, authors } from '@/components/activity-log/author';
import { Days } from '@/components/activity-log/days';
import { Entry } from '@/components/activity-log/entry';
import { EmptyState } from '@/components/empty-state';
import { FilterField } from '@/components/filters/filter-field';
import { type Choice, FilterSelect } from '@/components/filters/filter-select';
import { type ActiveFilter, FilteredList } from '@/components/filters/filtered-list';
import { RangeFields } from '@/components/filters/range-fields';
import { Pagination } from '@/components/pagination';
import { Badge } from '@/components/ui/badge';
import { FieldGroup } from '@/components/ui/field';
import { useFilterDrafts } from '@/hooks/use-filter-drafts';
import { appLayout } from '@/layouts/page-layouts';
import { daysText, draftsOf, filtersOf, noDrafts, withDays } from '@/lib/activity-filters';
import { dateLocales, isOne, type Translate, type TranslationKey, useTranslation } from '@/lib/i18n';
import { withMode } from '@/lib/property-filters';
import type { ActivityAction, ActivityEntry, ActivityFilters, ActivityLogName, Paginator } from '@/types';

type Type = { id: string; plural: string };

type Props = {
    entries: Paginator<ActivityEntry>;
    filters: ActivityFilters;
    users: { id: string; name: string }[];
    itemTypes: Type[];
    entityTypes: Type[];
};

const logNames: Record<ActivityLogName, TranslationKey> = {
    security: 'activity.log_security',
    users: 'activity.log_users',
    settings: 'nav.settings',
    item_types: 'nav.item_types',
    items: 'activity.log_items',
    entity_types: 'nav.entity_types',
    entities: 'nav.entities',
};

const actionNames: Record<ActivityAction, TranslationKey> = {
    added: 'activity.action_added',
    edited: 'activity.action_edited',
    deleted: 'activity.action_deleted',
    other: 'activity.action_other',
};

const filterNames = {
    log: 'activity.filter_log',
    type: 'activity.filter_type',
    action: 'activity.filter_action',
    author: 'activity.filter_author',
} as const satisfies Record<string, TranslationKey>;

/** The choices of a select, by value. */
function choicesOf(names: Record<string, TranslationKey>, t: Translate): Choice[] {
    return Object.entries(names).map(([value, label]) => ({ value, label: t(label) }));
}

const namesOf = (types: Type[]): Choice[] => types.map(({ id, plural }) => ({ value: id, label: plural }));

export default function Index({ entries, filters, users, itemTypes, entityTypes }: Props) {
    const t = useTranslation();
    const daysId = useId();
    const names = new Map(users.map((user) => [user.id, user.name]));
    const typeNames = {
        itemTypes: new Map(itemTypes.map(({ id, plural }) => [id, plural])),
        entityTypes: new Map(entityTypes.map(({ id, plural }) => [id, plural])),
    };
    const applied = filtersOf(draftsOf(filters));
    const { drafts, apply } = useFilterDrafts(applied, { draftsOf, filtersOf }, (filters) => filters);
    const authorOf = (entry: ActivityEntry) => authorName(entry, names.get(entry.causer_id ?? ''), t);
    const sentence = (entry: ActivityEntry) => {
        const tag = tagOf(entry, t, typeNames);

        return (
            <>
                {sentenceOf(entry, authorOf(entry), t)}
                {tag && (
                    <>
                        {' '}
                        <Badge
                            variant="outline"
                            className="text-muted-foreground max-w-full shrink align-middle font-normal whitespace-normal"
                        >
                            {tag}
                        </Badge>
                    </>
                )}
            </>
        );
    };

    const choices = {
        log: choicesOf(logNames, t),
        type: [...namesOf(itemTypes), ...namesOf(entityTypes)],
        action: choicesOf(actionNames, t),
        author: [...choicesOf(authors, t), ...users.map(({ id, name }) => ({ value: id, label: name }))],
    };
    const { author } = applied;
    if (author && !choices.author.some(({ value }) => value === author)) {
        choices.author.push({ value: author, label: t('activity.deleted_user', { id: author }) });
    }
    const chip = (name: TranslationKey, value: string) => t('filters.chip', { name: t(name), value });
    const active: ActiveFilter[] = (['log', 'type', 'action', 'author'] as const).flatMap((key) => {
        const chosen = choices[key].find(({ value }) => value === applied[key]);

        return chosen
            ? [{ key, label: chip(filterNames[key], chosen.label), onRemove: () => apply({ ...drafts, [key]: '' }) }]
            : [];
    });
    const days = appliedDays(applied, t);
    if (days) {
        active.push({
            key: 'date',
            label: chip('activity.filter_date', days),
            onRemove: () => apply(withDays(drafts, noDrafts.days)),
        });
    }

    const select = (key: keyof typeof filterNames) => ({
        label: t(filterNames[key]),
        value: drafts[key],
        onChange: (value: string) => apply({ ...drafts, [key]: value }),
    });
    const fields = (
        <FieldGroup>
            <FilterSelect {...select('log')} allLabel={t('activity.all_logs')} choices={choices.log} />
            <FilterSelect
                {...select('type')}
                allLabel={t('activity.all_types')}
                groups={[
                    { label: t('nav.item_types'), choices: namesOf(itemTypes) },
                    { label: t('nav.entity_types'), choices: namesOf(entityTypes) },
                ]}
            />
            <FilterSelect {...select('action')} allLabel={t('activity.all_actions')} choices={choices.action} />
            <FilterSelect {...select('author')} allLabel={t('activity.all_authors')} choices={choices.author} />
            <FilterField
                id={daysId}
                label={t('activity.filter_date')}
                modes={['exactly', 'between']}
                mode={drafts.days.mode}
                onModeChange={(mode) => apply(withDays(drafts, withMode(drafts.days, mode)))}
            >
                <RangeFields
                    id={daysId}
                    type="date"
                    label={t('activity.filter_date')}
                    value={drafts.days}
                    onChange={(days, typing) => apply(withDays(drafts, days), typing)}
                />
            </FilterField>
        </FieldGroup>
    );

    return (
        <>
            <Head title={t('activity.title')} />
            <FilteredList
                heading={
                    <div className="flex flex-col gap-1">
                        <h1 className="text-2xl font-semibold">{t('activity.title')}</h1>
                        <p className="text-muted-foreground">{t('activity.description')}</p>
                    </div>
                }
                fields={fields}
                active={active}
                onClear={() => apply(noDrafts)}
                results={t(isOne(entries.total, t) ? 'activity.results_one' : 'activity.results_other', {
                    count: entries.total,
                })}
                noMatch={entries.total === 0 && active.length > 0 ? t('activity.no_match_title') : null}
            >
                {entries.total === 0 ? (
                    <EmptyState
                        icon={HistoryIcon}
                        title={t('activity.empty_title')}
                        description={t('activity.empty_description')}
                    />
                ) : (
                    <>
                        <Days entries={entries.data}>
                            {(entry) => <Entry entry={entry} typeNames={typeNames} heading={sentence(entry)} />}
                        </Days>
                        <Pagination paginator={entries} />
                    </>
                )}
            </FilteredList>
        </>
    );
}

Index.layout = appLayout;

/** What the chip of the days says: “Dec 18, 2026”, “Dec 1 – 18, 2026”, “from Dec 1, 2026” or “until Dec 18, 2026”. */
function appliedDays({ date, from, to }: ActivityFilters, t: Translate): string | undefined {
    const locale = dateLocales[t.locale];
    if (date) return daysText(locale, date);
    if (from && to) return daysText(locale, from, to);
    if (from) return t('activity.date_from', { date: daysText(locale, from) });

    return to ? t('activity.date_until', { date: daysText(locale, to) }) : undefined;
}
