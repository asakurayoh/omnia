import { Head, Link, usePage } from '@inertiajs/react';
import { BotIcon, BotOffIcon } from 'lucide-react';

import { Button } from '@/components/ui/button';
import { CardContent, CardFooter } from '@/components/ui/card';
import { Checkbox } from '@/components/ui/checkbox';
import { Field, FieldContent, FieldDescription, FieldGroup, FieldLabel } from '@/components/ui/field';
import { Spinner } from '@/components/ui/spinner';
import { useForm } from '@/hooks/use-form';
import AuthLayout from '@/layouts/auth-layout';
import { useTranslation } from '@/lib/i18n';
import type { SharedProps } from '@/types';

type Props =
    | {
          name: string;
          /** The host the user goes back to, or `null` for an application on their own computer. */
          site: string | null;
          /** The assistant's request itself, which the answer is posted to. */
          action: string;
          problem?: undefined;
      }
    /** Why the request can't be trusted, as a translation key: the user then goes back nowhere. */
    | { problem: string };

export default function Authorize(props: Props) {
    const t = useTranslation();

    if (props.problem !== undefined) {
        const title = t('assistants.refused_title');

        return (
            <AuthLayout title={title} icon={<BotOffIcon className="size-8" />} description={t.message(props.problem)}>
                <Head title={title} />
                <CardContent className="flex flex-col">
                    <Button render={<Link href="/" />}>{t('email_link.to_app')}</Button>
                </CardContent>
            </AuthLayout>
        );
    }

    return <Approval {...props} />;
}

function Approval({ name, site, action }: { name: string; site: string | null; action: string }) {
    const t = useTranslation();
    const { user } = usePage<SharedProps>().props.auth;
    const form = useForm({ approved: false, can_write: false });
    const answer = (approved: boolean) => {
        form.transform((data) => ({ ...data, approved }));
        form.post(action);
    };

    return (
        <AuthLayout
            title={t('assistants.connect_title', { name })}
            icon={<BotIcon className="size-8" />}
            description={t('assistants.connect_description', {
                name,
                user: user?.name ?? '',
                email: user?.email ?? '',
            })}
        >
            <Head title={t('assistants.connect_tab', { name })} />
            <CardContent>
                <form
                    onSubmit={(event) => {
                        event.preventDefault();
                        answer(true);
                    }}
                >
                    <FieldGroup>
                        <Field orientation="horizontal">
                            <Checkbox id="can-read" checked disabled />
                            <FieldContent>
                                <FieldLabel htmlFor="can-read">{t('assistants.right_read')}</FieldLabel>
                                <FieldDescription>{t('assistants.right_read_description')}</FieldDescription>
                            </FieldContent>
                        </Field>
                        <Field orientation="horizontal">
                            <Checkbox
                                id="can-write"
                                checked={form.data.can_write}
                                onCheckedChange={(checked) => form.setData('can_write', checked === true)}
                            />
                            <FieldContent>
                                <FieldLabel htmlFor="can-write">{t('assistants.right_write')}</FieldLabel>
                                <FieldDescription>{t('assistants.right_write_description')}</FieldDescription>
                            </FieldContent>
                        </Field>
                        <div className="flex flex-col gap-2">
                            <Button type="submit" disabled={form.processing}>
                                {form.processing && <Spinner data-icon="inline-start" />}
                                {t('assistants.connect')}
                            </Button>
                            <Button
                                type="button"
                                variant="outline"
                                disabled={form.processing}
                                onClick={() => answer(false)}
                            >
                                {t('common.cancel')}
                            </Button>
                        </div>
                    </FieldGroup>
                </form>
            </CardContent>
            <CardFooter className="text-muted-foreground justify-center text-center text-xs">
                <p className="wrap-anywhere">
                    {site ? t('assistants.goes_back', { site }) : t('assistants.goes_back_local')}
                </p>
            </CardFooter>
        </AuthLayout>
    );
}
