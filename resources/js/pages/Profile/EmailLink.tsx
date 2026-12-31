import { Form } from '@inertiajs/react';

import { Button } from '@/components/ui/button';
import { useAddresses } from '@/hooks/use-addresses';
import { type Text, useTranslate } from '@/i18n';
import { FormLayout } from '@/layouts/form-layout';

/** Confirming an address that the account just left, `return`, undoes the change that left it. */
export type Kind = 'confirm' | 'return' | 'undo';

interface Props {
    kind: Kind;
    title: string;
    /** The address that will sign in. */
    email: string;
    /** Whose account it is. */
    name: string;
    token: string;
}

const texts: Record<Kind, { description: Text; button: Text }> = {
    confirm: { description: 'You will sign in to Omnia with :email.', button: 'Confirm my address' },
    return: {
        description: 'You will sign in with :email again, and be signed out everywhere.',
        button: 'Confirm my address',
    },
    undo: {
        description: 'You will sign in with :email again, and be signed out everywhere.',
        button: 'Undo the change',
    },
};

/** Where a link sent by email leads. Nothing happens until the person presses the button. */
export default function EmailLink({ kind, title, email, name, token }: Props) {
    const t = useTranslate();
    const { confirmEmail, undoEmail } = useAddresses();
    const { description, button } = texts[kind];

    return (
        <FormLayout title={title} description={t(description, { email })}>
            <p className="wrap-anywhere">{t('Account: :name', { name })}</p>
            <Form action={kind === 'undo' ? undoEmail : confirmEmail} method="post">
                {({ processing }) => (
                    <>
                        <input type="hidden" name="token" value={token} />
                        <Button type="submit" disabled={processing} className="w-full">
                            {t(button)}
                        </Button>
                    </>
                )}
            </Form>
        </FormLayout>
    );
}
