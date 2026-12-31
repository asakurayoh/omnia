import { useState } from 'react';

import { Choice } from '@/components/choice';
import { useTranslate } from '@/i18n';
import type { Role } from '@/lib/roles';

/** The field `role` of a form. */
export function RoleChoice({ selected, error }: { selected?: Role; error?: string }) {
    const t = useTranslate();
    const [role, setRole] = useState(selected);

    return (
        <div className="flex flex-col gap-2">
            <Choice
                name="role"
                label={t('Role')}
                options={[
                    { value: 'reader', label: t('Reader'), help: t('Sees everything in the space.') },
                    { value: 'member', label: t('Member'), help: t('Also takes care of the items.') },
                    { value: 'manager', label: t('Manager'), help: t('Also manages the settings and the members.') },
                ]}
                selected={selected}
                error={error}
                onChange={setRole}
            />
            <p role="status" className="text-sm font-semibold">
                {role === 'manager' && t("A manager can't be removed or given a lower role without their agreement.")}
            </p>
        </div>
    );
}
