import { CircleAlertIcon } from 'lucide-react';

import { ruleErrorId } from '@/components/items/value-field';
import { Alert, AlertDescription } from '@/components/ui/alert';
import { useTranslation } from '@/lib/i18n';

/**
 * The errors of the rules that tie several fields together, at the top of their form, one per line: these fields are red
 * without a message of their own, and describe themselves with this one.
 */
export function RuleErrors({ form, errors }: { form: string; errors: object }) {
    const t = useTranslation();
    const broken = Object.entries(errors as Record<string, string | undefined>).filter(
        ([field, message]) => field.startsWith('rules.') && message,
    );
    if (broken.length === 0) return null;

    return (
        <Alert variant="destructive" className="border-destructive/50 bg-destructive/5 text-destructive">
            <CircleAlertIcon />
            <AlertDescription className="text-destructive! wrap-anywhere">
                {broken.map(([field, message]) => (
                    <p key={field} id={ruleErrorId(form, field)}>
                        {t.message(message)}
                    </p>
                ))}
            </AlertDescription>
        </Alert>
    );
}
