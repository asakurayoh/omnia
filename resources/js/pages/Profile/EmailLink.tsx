import { Form } from '@inertiajs/react';

import { Button } from '@/components/ui/button';
import { useAddresses } from '@/hooks/use-addresses';
import { type Text, useTranslate } from '@/i18n';
import { FormLayout } from '@/layouts/form-layout';

export type Kind = 'confirm' | 'undo';

interface Props {
    kind: Kind;
    title: string;
    /** The address that will sign in. */
    email: string;
    token: string;
}

const texts: Record<Kind, { description: Text; button: Text }> = {
    confirm: { description: 'You will sign in to Omnia with :email.', button: 'Confirm my address' },
    undo: {
        description: 'You will sign in with :email again, and be signed out everywhere.',
        button: 'Undo the change',
    },
};

/** Where a link sent by email leads. Nothing happens until the person presses the button. */
export default function EmailLink({ kind, title, email, token }: Props) {
    const t = useTranslate();
    const { confirmEmail, undoEmail } = useAddresses();
    const { description, button } = texts[kind];

    return (
        <FormLayout title={title} description={t(description, { email })}>
            <Form action={kind === 'confirm' ? confirmEmail : undoEmail} method="post">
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
