import { ChevronRightIcon, PencilIcon, PlusIcon, ShieldCheckIcon, Trash2Icon } from 'lucide-react';
import { useRef, useState } from 'react';

import { FormDialogBody, FormDialogContent } from '@/components/form-dialog';
import { RuleDialog } from '@/components/types/rule-dialog';
import { RuleSentence } from '@/components/types/rule-sentence';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { Dialog } from '@/components/ui/dialog';
import { useTranslation } from '@/lib/i18n';
import { maxRules, type RuleDraft } from '@/lib/type-rules';
import { bodyContainer } from '@/lib/utils';
import type { PropertyDraft } from '@/types';

type Props = {
    typeName: string;
    properties: PropertyDraft[];
    rules: RuleDraft[];
    onChange: (rules: RuleDraft[]) => void;
};

/**
 * The row under the properties of a type that says how many rules tie them together, and opens their list. The form of
 * the properties holds them, and saves them.
 */
export function TypeRules(props: Props) {
    const t = useTranslation();
    const [open, setOpen] = useState(false);
    const { typeName, rules } = props;
    const count = rules.length;

    return (
        <>
            <button
                type="button"
                onClick={() => setOpen(true)}
                className="hover:bg-muted/50 focus-visible:border-ring focus-visible:ring-ring/50 flex w-full items-center gap-3 rounded-xl border px-4 py-3 text-left outline-none focus-visible:ring-[3px]"
            >
                <ShieldCheckIcon className="text-muted-foreground size-5 shrink-0" />
                <span className="flex min-w-0 flex-1 flex-col gap-0.5 text-sm">
                    <span className="font-medium">{t('type_rules.title')}</span>
                    <span className="text-muted-foreground">{t('type_rules.description')}</span>
                </span>
                <Badge variant="secondary">
                    {count === 0
                        ? t('type_rules.none')
                        : t(`type_rules.count_${count === 1 ? 'one' : 'other'}`, { count })}
                </Badge>
                <ChevronRightIcon className="text-muted-foreground size-4 shrink-0" />
            </button>
            <Dialog open={open} onOpenChange={setOpen} container={bodyContainer()}>
                <FormDialogContent
                    title={t('type_rules.title_of', { name: typeName })}
                    description={t('type_rules.list_description')}
                >
                    <FormDialogBody>
                        <RuleList {...props} />
                    </FormDialogBody>
                </FormDialogContent>
            </Dialog>
        </>
    );
}

function RuleList({ properties, rules, onChange }: Props) {
    const t = useTranslation();
    const [open, setOpen] = useState(false);
    const [editing, setEditing] = useState<RuleDraft | null>(null);
    const addButton = useRef<HTMLButtonElement>(null);
    const labels = new Map(properties.map(({ key, label }) => [key, label]));

    const edit = (rule: RuleDraft | null) => {
        setEditing(rule);
        setOpen(true);
    };
    const save = (rule: RuleDraft) =>
        onChange(
            rules.some(({ key }) => key === rule.key)
                ? rules.map((other) => (other.key === rule.key ? rule : other))
                : [...rules, rule],
        );

    return (
        <>
            {rules.length === 0 ? (
                <div className="flex flex-col items-center gap-3 px-6 py-10 text-center">
                    <span className="bg-muted text-muted-foreground flex size-10 items-center justify-center rounded-full">
                        <ShieldCheckIcon className="size-5" />
                    </span>
                    <div className="flex flex-col gap-1">
                        <p className="font-medium">{t('type_rules.empty_title')}</p>
                        <p className="text-muted-foreground max-w-sm text-sm">{t('type_rules.empty_description')}</p>
                    </div>
                    <Button ref={addButton} type="button" onClick={() => edit(null)}>
                        <PlusIcon />
                        {t('type_rules.add')}
                    </Button>
                </div>
            ) : (
                <>
                    <ul className="divide-y rounded-xl border">
                        {rules.map((rule) => (
                            <li key={rule.key} className="flex items-center gap-2 py-2 pr-2 pl-4">
                                <span className="min-w-0 flex-1 text-sm wrap-anywhere">
                                    <RuleSentence rule={rule} labelOf={(property) => labels.get(property) ?? ''} />
                                </span>
                                <Button
                                    type="button"
                                    variant="ghost"
                                    size="icon"
                                    aria-label={t('common.edit')}
                                    onClick={() => edit(rule)}
                                >
                                    <PencilIcon />
                                </Button>
                                <Button
                                    type="button"
                                    variant="ghost"
                                    size="icon"
                                    aria-label={t('common.delete')}
                                    onClick={() => onChange(rules.filter(({ key }) => key !== rule.key))}
                                    className="text-muted-foreground hover:text-destructive"
                                >
                                    <Trash2Icon />
                                </Button>
                            </li>
                        ))}
                    </ul>
                    <Button
                        ref={addButton}
                        type="button"
                        variant="outline"
                        className="self-start"
                        disabled={rules.length >= maxRules}
                        onClick={() => edit(null)}
                    >
                        <PlusIcon />
                        {t('type_rules.add')}
                    </Button>
                </>
            )}
            <RuleDialog
                open={open}
                onOpenChange={setOpen}
                rule={editing}
                others={rules.filter(({ key }) => key !== editing?.key)}
                properties={properties}
                onSubmit={save}
                // The first rule replaces the button that opened it.
                finalFocus={editing ? undefined : () => addButton.current}
            />
        </>
    );
}
