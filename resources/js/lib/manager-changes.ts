import type { Text } from '@/i18n';

/** What a manager asks for about another one. */
export type ManagerChange = 'member' | 'reader' | 'removal';

export const changeNames: Record<ManagerChange, Text> = {
    member: 'Become a member',
    reader: 'Become a reader',
    removal: 'Be removed from the space',
};
