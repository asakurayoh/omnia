import { router } from '@inertiajs/react';
import { InfoIcon } from 'lucide-react';
import { useState } from 'react';

import { DeleteDialog } from '@/components/delete-dialog';
import { type Refusal, RefusalDialog } from '@/components/refusal-dialog';
import { useTypeFamily } from '@/components/types/type-family';
import { Alert, AlertDescription } from '@/components/ui/alert';
import { Button } from '@/components/ui/button';
import { useTranslation } from '@/lib/i18n';
import { propertiesUsing, typesUsing } from '@/lib/shared-properties';

const noteQuantities: Record<number, 'one' | 'two' | 'three'> = { 1: 'one', 2: 'two', 3: 'three' };
const stopQuantities: Record<number, 'one' | 'two'> = { 1: 'one', 2: 'two' };

/**
 * In the dialog of a shared property: the types that a change also reaches, and the button that gives each its own.
 * `typeName` is the type it was opened from, which may not use it yet; there is none from the section of the shared
 * properties.
 */
export function SharedPropertyNote({
    property,
    typeName,
    isNew,
    disabled,
    onStopped,
}: {
    property: { id: string; label: string };
    typeName?: string;
    /** Whether the type it was opened from has yet to be saved with it. */
    isNew: boolean;
    disabled: boolean;
    onStopped: () => void;
}) {
    const t = useTranslation();
    const { sharing, links } = useTypeFamily();
    const [refusal, setRefusal] = useState<Refusal | null>(null);
    const [stopping, setStopping] = useState<string[] | null>(null);
    const users = typesUsing(sharing?.itemTypes ?? [], property.id).map(({ plural }) => plural);
    const names = isNew && typeName ? [...users, typeName] : users;
    /** Whether items are linked both ways through it: these links are common to its types. */
    const isLinking = propertiesUsing(sharing?.itemTypes ?? [], property.id).some(
        ({ id, two_way }) => two_way && links?.linkedTypeCounts?.[id],
    );
    const refuse = (description: string) =>
        setRefusal({ title: t('shared_properties.stop_refused_title', { name: property.label }), description });
    if (names.length === 0) return null;

    const sentences = [
        t(`shared_properties.note_${noteQuantities[names.length] ?? 'other'}`, {
            names: t.list(names),
            count: names.length,
        }),
        ...(typeName && names.length > 1 ? [t('shared_properties.note_required', { name: typeName })] : []),
    ];

    const stop = () =>
        router.delete(`/item-types/shared-properties/${property.id}/sharing`, {
            preserveScroll: true,
            onSuccess: onStopped,
            // Items may have been linked since the page loaded.
            onError: (errors) => refuse(t.message(errors.shared_property) ?? t('errors.unexpected')),
        });

    return (
        <Alert>
            <InfoIcon />
            <AlertDescription>
                <p>{sentences.join(' ')}</p>
                {!isNew && (
                    <Button
                        type="button"
                        variant="outline"
                        size="sm"
                        className="text-foreground mt-2"
                        disabled={disabled}
                        onClick={() => (isLinking ? refuse(t('errors.shared_property_two_way')) : setStopping(users))}
                    >
                        {t('shared_properties.stop')}
                    </Button>
                )}
            </AlertDescription>
            <DeleteDialog
                target={stopping}
                title={() => t('shared_properties.stop_title', { name: property.label })}
                description={(types) =>
                    t(`shared_properties.stop_${stopQuantities[types.length] ?? 'other'}`, {
                        names: t.list(types),
                        name: property.label,
                    })
                }
                confirmLabel={t('shared_properties.stop')}
                confirmVariant="default"
                overForm
                onOpenChange={(open) => !open && setStopping(null)}
                onConfirm={stop}
            />
            <RefusalDialog refusal={refusal} onClose={() => setRefusal(null)} />
        </Alert>
    );
}
