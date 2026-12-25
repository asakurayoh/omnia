import { toast } from '@ui-sdk/react/toast';
import { CopyIcon } from 'lucide-react';

import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { useTranslation } from '@/lib/i18n';

/** An address to give to another service, with a button that copies it. Without `id`, for a label, it needs `label`. */
export function CopyField({ value, id, label }: { value: string; id?: string; label?: string }) {
    const t = useTranslation();

    return (
        <div className="flex gap-2">
            <Input id={id} value={value} readOnly aria-label={label} className="font-mono" />
            <Button
                type="button"
                variant="outline"
                size="icon"
                aria-label={t('settings.copy')}
                onClick={() => {
                    void navigator.clipboard.writeText(value);
                    toast.success(t('settings.copied'));
                }}
            >
                <CopyIcon />
            </Button>
        </div>
    );
}
