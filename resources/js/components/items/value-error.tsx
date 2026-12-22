import { Checkbox } from '@/components/ui/checkbox';
import { Field, FieldError, FieldLabel } from '@/components/ui/field';
import { useTranslation } from '@/lib/i18n';
import { cn } from '@/lib/utils';

/** What is wrong with a value. */
export type ValueProblem = {
    message: string;
    /** Only when the user may save the value anyway. */
    acceptance?: { accepted: boolean; onChange: (accepted: boolean) => void };
};

/** Whether the problem prevents saving: not once the user accepts it. */
export function isRefused(problem: ValueProblem | undefined): boolean {
    return !!problem && !problem.acceptance?.accepted;
}

/** The error under the field of a value and, when only its format is wrong, the checkbox that saves it anyway. */
export function ValueError({
    problem,
    id,
    className,
}: {
    problem: ValueProblem | undefined;
    /** The id of the field, which that of the checkbox follows. */
    id: string;
    className?: string;
}) {
    const t = useTranslation();
    if (!problem) return null;

    const { message, acceptance } = problem;

    return (
        <div className={cn('flex flex-col gap-2', className)}>
            <FieldError>{message}</FieldError>
            {acceptance && (
                // Not in the red of the field around it: accepting the error isn't one.
                <Field orientation="horizontal" className="text-foreground">
                    <Checkbox
                        id={`${id}-accept`}
                        checked={acceptance.accepted}
                        onCheckedChange={(checked) => acceptance.onChange(checked === true)}
                    />
                    <FieldLabel htmlFor={`${id}-accept`} className="font-normal">
                        {t('items.accept_format')}
                    </FieldLabel>
                </Field>
            )}
        </div>
    );
}
