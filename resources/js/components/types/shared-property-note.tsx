import { router } from '@inertiajs/react';
import { InfoIcon } from 'lucide-react';
import { useState } from 'react';

import { DeleteDialog } from '@/components/delete-dialog';
import { useTypeFamily } from '@/components/types/type-family';
import { Alert, AlertDescription } from '@/components/ui/alert';
import { Button } from '@/components/ui/button';
import { useTranslation } from '@/lib/i18n';
import { typesUsing } from '@/lib/shared-properties';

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
    const { sharing } = useTypeFamily();
    const [stopping, setStopping] = useState<string[] | null>(null);
    const users = typesUsing(sharing?.itemTypes ?? [], property.id).map(({ plural }) => plural);
    const names = isNew && typeName ? [...users, typeName] : users;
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
                        onClick={() => setStopping(users)}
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
        </Alert>
    );
}
