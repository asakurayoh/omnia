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

export type Gender = 'masculine' | 'feminine';

export type PropertyKind = 'text' | 'long_text' | 'number' | 'boolean';

export type Property = {
    id: string;
    label: string;
    slug: string;
    kind: PropertyKind;
    required: boolean;
};

/** A property in a form: `id` is missing until it is saved, and `key` tells the rows apart. */
export type PropertyDraft = Omit<Property, 'id'> & { id?: string; key: string };

/** What step 1 of the item type wizard defines. */
export type ItemTypeName = {
    singular: string;
    plural: string;
    gender: Gender;
    slug: string;
};

export type ItemType = ItemTypeName & {
    id: string;
    properties: Property[];
};
