import { Head, router } from '@inertiajs/react';
import { HistoryIcon } from 'lucide-react';

import { sentenceOf, tagOf } from '@/components/activity-log/activity-entry';
import { Days } from '@/components/activity-log/days';
import { Entry } from '@/components/activity-log/entry';
import { EmptyState } from '@/components/empty-state';
import { Pagination } from '@/components/pagination';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { Field, FieldLabel } from '@/components/ui/field';
import { Select, SelectContent, SelectGroup, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select';
import { appLayout } from '@/layouts/page-layouts';
import { type TranslationKey, useTranslation } from '@/lib/i18n';
import type { ActivityEntry, ActivityLogName, Paginator } from '@/types';

type Filters = { log: ActivityLogName | null; author: string | null };

type Props = {
    entries: Paginator<ActivityEntry>;
    filters: Filters;
    users: { id: string; name: string }[];
    itemTypes: { id: string; plural: string }[];
    entityTypes: { id: string; plural: string }[];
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

/** The authors that are not users. */
const authors: Record<string, TranslationKey> = {
    console: 'activity.console',
};

/** The filters apply at once and stay in the address, so a filtered page can be bookmarked or shared. */
function applyFilters(filters: Filters) {
    router.get('/activity-log', Object.fromEntries(Object.entries(filters).filter(([, value]) => value)), {
        preserveState: true,
        preserveScroll: true,
        replace: true,
    });
}

export default function Index({ entries, filters, users, itemTypes, entityTypes }: Props) {
    const t = useTranslation();
    const names = new Map(users.map((user) => [user.id, user.name]));
    const typeNames = {
        itemTypes: new Map(itemTypes.map(({ id, plural }) => [id, plural])),
        entityTypes: new Map(entityTypes.map(({ id, plural }) => [id, plural])),
    };
    const filtered = Boolean(filters.log || filters.author);
    const authorOf = ({ causer_type: type, causer_id: id }: ActivityEntry) => {
        if (type === 'user' && id) return names.get(id) ?? t('activity.deleted_user', { id });

        return t(authors[type ?? ''] ?? 'activity.unknown_author');
    };
    const heading = (entry: ActivityEntry) => {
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

    return (
        <>
            <Head title={t('activity.title')} />
            <div className="flex flex-col gap-1">
                <h1 className="text-2xl font-semibold">{t('activity.title')}</h1>
                <p className="text-muted-foreground">{t('activity.description')}</p>
            </div>
            <div className="flex flex-col gap-4 sm:flex-row">
                <FilterSelect
                    id="activity-log-filter"
                    label={t('activity.filter_log')}
                    allLabel={t('activity.all_logs')}
                    value={filters.log}
                    items={Object.entries(logNames).map(([value, label]) => ({ value, label: t(label) }))}
                    onChange={(log) => applyFilters({ ...filters, log: log as ActivityLogName | null })}
                />
                <FilterSelect
                    id="activity-author-filter"
                    label={t('activity.filter_author')}
                    allLabel={t('activity.all_authors')}
                    value={filters.author}
                    items={[
                        ...Object.entries(authors).map(([value, label]) => ({ value, label: t(label) })),
                        ...users.map((user) => ({ value: user.id, label: user.name })),
                    ]}
                    onChange={(author) => applyFilters({ ...filters, author })}
                />
            </div>
            {entries.data.length === 0 ? (
                <EmptyState
                    icon={HistoryIcon}
                    title={t(filtered ? 'activity.no_match_title' : 'activity.empty_title')}
                    description={t(filtered ? 'activity.no_match_description' : 'activity.empty_description')}
                >
                    {filtered && (
                        <Button variant="outline" onClick={() => applyFilters({ log: null, author: null })}>
                            {t('activity.clear_filters')}
                        </Button>
                    )}
                </EmptyState>
            ) : (
                <>
                    <Days entries={entries.data}>
                        {(entry) => <Entry entry={entry} typeNames={typeNames} heading={heading(entry)} />}
                    </Days>
                    <Pagination paginator={entries} />
                </>
            )}
        </>
    );
}

Index.layout = appLayout;

const ALL = 'all';

/** A labelled select whose first choice, “All …”, clears the filter. */
function FilterSelect({
    id,
    label,
    allLabel,
    value,
    items,
    onChange,
}: {
    id: string;
    label: string;
    allLabel: string;
    value: string | null;
    items: { value: string; label: string }[];
    onChange: (value: string | null) => void;
}) {
    const choices = [{ value: ALL, label: allLabel }, ...items];

    return (
        <Field className="sm:w-56">
            <FieldLabel id={id}>{label}</FieldLabel>
            <Select<string>
                value={value ?? ALL}
                items={choices}
                onValueChange={(chosen) => onChange(chosen && chosen !== ALL ? chosen : null)}
            >
                <SelectTrigger aria-labelledby={id} className="w-full">
                    <SelectValue />
                </SelectTrigger>
                <SelectContent>
                    <SelectGroup>
                        {choices.map((choice) => (
                            <SelectItem key={choice.value} value={choice.value}>
                                {choice.label}
                            </SelectItem>
                        ))}
                    </SelectGroup>
                </SelectContent>
            </Select>
        </Field>
    );
}
