import { router } from '@inertiajs/react';
import { toast } from '@ui-sdk/react/toast';
import { TriangleAlertIcon } from 'lucide-react';
import { useEffect, useId, useState } from 'react';

import { DeleteDialog } from '@/components/delete-dialog';
import { type Comparison, comparedProperties, type Users, usersOf } from '@/components/entities/merge-comparison';
import { FormDialogBody, FormDialogContent, FormDialogFooter } from '@/components/form-dialog';
import { EntityCombobox } from '@/components/items/entity-combobox';
import { itemTitle } from '@/components/items/item-title';
import { ShownValue } from '@/components/shown-value';
import { Alert, AlertDescription, AlertTitle } from '@/components/ui/alert';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { Dialog } from '@/components/ui/dialog';
import { Field, FieldError, FieldLabel } from '@/components/ui/field';
import { Spinner } from '@/components/ui/spinner';
import { rememberDeleted } from '@/hooks/use-deleted-records';
import { useEntityLinks, useLinkedEntities } from '@/hooks/use-entity-links';
import { useRetained } from '@/hooks/use-retained';
import { fetchJson } from '@/lib/fetch-json';
import { useTranslation } from '@/lib/i18n';
import { type CardValues, hasValue } from '@/lib/item-header';
import { lowercaseName } from '@/lib/text';
import { cn } from '@/lib/utils';
import type { Entity, EntityType, Property } from '@/types';

/** Merges `entity` with another one of its `type`, chosen in the dialog; it is open while there is one. */
export function MergeDialog({
    entity,
    type,
    entityTypes,
    onClose,
}: {
    entity: Entity | null;
    type: EntityType;
    /** Every entity type, in their order. */
    entityTypes: EntityType[];
    onClose: () => void;
}) {
    const t = useTranslation();
    const links = useLinkedEntities();
    const shown = useRetained(entity);

    return (
        <Dialog open={!!entity} onOpenChange={(open) => !open && onClose()}>
            {shown && (
                <FormDialogContent
                    wide
                    title={t('entities.merge_title', {
                        name: itemTitle(type, links.named(type.properties, shown.values), t),
                    })}
                    description={t(`entities.merge_description_${type.gender}`, {
                        name: lowercaseName(type.singular.trim()),
                    })}
                >
                    <MergeForm key={shown.id} entity={shown} type={type} entityTypes={entityTypes} onClose={onClose} />
                </FormDialogContent>
            )}
        </Dialog>
    );
}

function MergeForm({
    entity,
    type,
    entityTypes,
    onClose,
}: {
    entity: Entity;
    type: EntityType;
    entityTypes: EntityType[];
    onClose: () => void;
}) {
    const t = useTranslation();
    const id = useId();
    const [other, setOther] = useState<string | null>(null);
    const [comparison, setComparison] = useState<Comparison | null>(null);
    const [error, setError] = useState<string>();
    /** Whether the other entity is kept, rather than the one that the dialog opened on. */
    const [isSwitched, setSwitched] = useState(false);
    const [confirming, setConfirming] = useState<{ kept: Side; deleted: Side } | null>(null);
    const [processing, setProcessing] = useState(false);
    // The page may not know the entities that the other one links to.
    const links = useEntityLinks(entityTypes, comparison?.linkedEntities ?? {});

    useEffect(() => {
        if (!other) return;
        const controller = new AbortController();
        fetchJson<Comparison>(`/entities/${entity.id}/merge?${new URLSearchParams({ with: other })}`, controller.signal)
            .then(setComparison)
            .catch(() => {
                if (!controller.signal.aborted) setError(t('entities.merge_load_failed'));
            });

        return () => controller.abort();
    }, [entity.id, other]);

    const choose = (chosen: string | null) => {
        setOther(chosen);
        setComparison(null);
        setError(undefined);
        setSwitched(false);
    };

    const sides = comparison?.entities.map((one): Side => ({
        id: one.id,
        name: itemTitle(type, links.named(type.properties, one.values), t),
        values: links.detailed(type.properties, one.values, undefined, `/entities/${one.id}`),
        users: usersOf(one.id, comparison, entityTypes, t),
    }));
    const [kept, deleted] = isSwitched ? [sides?.[1], sides?.[0]] : [sides?.[0], sides?.[1]];
    const properties = sides
        ? comparedProperties(
              type,
              sides.map(({ values }) => values),
          )
        : [];

    const merge = ({ kept, deleted }: { kept: Side; deleted: Side }) =>
        router.post(
            `/entities/${kept.id}/merge`,
            { with: deleted.id },
            {
                preserveScroll: true,
                onStart: () => setProcessing(true),
                onFinish: () => setProcessing(false),
                onSuccess: () => {
                    rememberDeleted([deleted.id]);
                    onClose();
                    toast.success(
                        t.boldMessage('entities.merged', {
                            kept: kept.name,
                            deleted: deleted.name,
                        }),
                    );
                },
                // It may be gone since it was chosen.
                onError: (errors) => setError(t.message(errors.with)),
            },
        );

    return (
        <>
            <FormDialogBody>
                <Field data-invalid={!!error}>
                    <FieldLabel htmlFor={`${id}-with`} required>
                        {t('entities.merge_with')}
                    </FieldLabel>
                    <EntityCombobox
                        required
                        entityType={type.id}
                        id={`${id}-with`}
                        value={other}
                        onChange={choose}
                        invalid={!!error}
                        use="filter"
                        except={[entity.id]}
                    />
                    <FieldError>{error}</FieldError>
                </Field>
                {other && !comparison && !error && (
                    <p role="status" className="text-muted-foreground py-6 text-center text-sm">
                        {t('entities.loading')}
                    </p>
                )}
                {sides && kept && deleted && (
                    <>
                        <fieldset className="grid gap-3 sm:grid-cols-2">
                            <legend className="sr-only">{t('entities.merge_choice')}</legend>
                            {sides.map((side, index) => (
                                <SideCard
                                    key={side.id}
                                    group={`${id}-kept`}
                                    side={side}
                                    properties={properties}
                                    isKept={side === kept}
                                    onKeep={() => setSwitched(index === 1)}
                                />
                            ))}
                        </fieldset>
                        <Alert>
                            <TriangleAlertIcon />
                            <AlertTitle>{t('entities.merge_warning')}</AlertTitle>
                            <AlertDescription className="wrap-anywhere">
                                {deleted.users.count === 0
                                    ? t('entities.merge_no_links', { deleted: deleted.name })
                                    : t(`entities.merge_links_${deleted.users.count === 1 ? 'one' : 'other'}`, {
                                          users: deleted.users.subject,
                                          kept: kept.name,
                                          deleted: deleted.name,
                                      })}
                            </AlertDescription>
                        </Alert>
                    </>
                )}
            </FormDialogBody>
            <FormDialogFooter>
                <Button
                    type="button"
                    variant="destructive"
                    disabled={!kept || !deleted || !!error || processing}
                    onClick={() => kept && deleted && setConfirming({ kept, deleted })}
                >
                    {processing && <Spinner />}
                    {t('entities.merge')}
                </Button>
                <Button type="button" variant="outline" onClick={onClose}>
                    {t('common.cancel')}
                </Button>
            </FormDialogFooter>
            <DeleteDialog
                target={confirming}
                title={({ kept, deleted }) =>
                    t('entities.merge_confirm_title', { kept: kept.name, deleted: deleted.name })
                }
                description={({ deleted }) => t('entities.merge_confirm_description', { deleted: deleted.name })}
                confirmLabel={t('entities.merge')}
                overForm
                onOpenChange={(open) => !open && setConfirming(null)}
                onConfirm={merge}
            />
        </>
    );
}

/** One of the two entities, as the dialog shows it. */
type Side = { id: string; name: string; values: CardValues; users: Users };

/** An entity with its values and what uses it. A click on it, wherever it is, keeps it. */
function SideCard({
    group,
    side,
    properties,
    isKept,
    onKeep,
}: {
    group: string;
    side: Side;
    properties: Property[];
    isKept: boolean;
    onKeep: () => void;
}) {
    const t = useTranslation();
    const id = useId();

    return (
        <label
            className={cn(
                'has-focus-visible:ring-ring/50 flex min-w-0 cursor-pointer flex-col gap-3 rounded-lg border p-4 has-focus-visible:ring-[3px]',
                isKept && 'border-primary ring-primary ring-1',
            )}
        >
            <span className="flex items-start gap-2">
                <input
                    type="radio"
                    name={group}
                    checked={isKept}
                    onChange={onKeep}
                    aria-labelledby={`${id}-name ${id}-outcome`}
                    aria-describedby={`${id}-values`}
                    className="accent-primary mt-0.5 size-4 shrink-0 outline-none"
                />
                <span id={`${id}-name`} className="min-w-0 flex-1 text-sm font-medium wrap-anywhere">
                    {side.name}
                </span>
                <Badge id={`${id}-outcome`} variant={isKept ? 'default' : 'secondary'}>
                    {t(isKept ? 'entities.merge_kept' : 'entities.merge_deleted')}
                </Badge>
            </span>
            <dl
                id={`${id}-values`}
                className="grid grid-cols-[minmax(0,max-content)_minmax(0,1fr)] gap-x-4 gap-y-1.5 text-sm"
            >
                {properties.map((property) => (
                    <Line key={property.id} label={property.label}>
                        {hasValue(side.values, property.id) ? (
                            <ShownValue value={side.values[property.id]} label={property.label} name={side.name} />
                        ) : (
                            '—'
                        )}
                    </Line>
                ))}
                <Line label={t('entities.merge_used_by')}>{side.users.text || t('entities.merge_unused')}</Line>
            </dl>
        </label>
    );
}

function Line({ label, children }: { label: string; children: React.ReactNode }) {
    return (
        <div className="contents">
            <dt className="text-muted-foreground wrap-anywhere">{label}</dt>
            <dd className="wrap-anywhere whitespace-pre-line">{children}</dd>
        </div>
    );
}
