import type { Text } from '@/i18n';

/** What someone may do in a space. */
export type Role = 'manager' | 'member' | 'reader';

export const roleNames: Record<Role, Text> = { manager: 'Manager', member: 'Member', reader: 'Reader' };
