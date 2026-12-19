import type { Locale } from '@/lib/i18n';

export type User = {
    id: number;
    name: string;
    email: string;
    is_admin: boolean;
};

export type SharedProps = {
    name: string;
    locale: Locale;
    auth: { user: User | null };
    status: string | null;
};
