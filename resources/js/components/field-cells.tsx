import type { ReactNode } from 'react';

import { useTranslate } from '@/i18n';

/** What a list tells about any field. */
export interface ListedField {
    id: string;
    name: string;
    address: string;
    /** The title of its kind. */
    kind: string;
    settings: { label: string; value: string }[];
}

/** What tells a field from the others: its name, with its address when several have the same name. */
export function fieldLabel({ name, address }: ListedField, fields: readonly ListedField[]) {
    return fields.filter((field) => field.name === name).length > 1 ? `${name} (${address})` : name;
}

/** The name of a field, with its address below, then anything else. */
export function FieldName({ field, children }: { field: ListedField; children?: ReactNode }) {
    return (
        <div className="max-lg:text-right">
            <span className="font-semibold">{field.name}</span>
            <span className="block text-muted-foreground">{field.address}</span>
            {children}
        </div>
    );
}

/** The kind of a field, with its settings below. */
export function FieldKindCell({ field: { kind, settings } }: { field: ListedField }) {
    const t = useTranslate();

    return (
        <div className="max-lg:text-right">
            {kind}
            {settings.length > 0 && (
                <ul className="text-muted-foreground">
                    {settings.map(({ label, value }) => (
                        <li key={label}>{t(':label: :value', { label, value })}</li>
                    ))}
                </ul>
            )}
        </div>
    );
}
