import { expect, it } from 'vite-plus/test';

import { actionOf, eventActions } from '@/components/activity-log/action';

// `tests/activity_log_filters.rs` checks that the server filters every event under the same action.
import actions from '../../../../tests/fixtures/activity-actions.json';

it('gives every event the action that the server filters it by', () => {
    for (const [event, action] of Object.entries(actions)) expect(actionOf(event), event).toBe(action);
    expect(actionOf(null)).toBe('other');
});

it('gives no action to an event that the list shared with the server lacks', () => {
    expect(Object.keys(actions)).toEqual(expect.arrayContaining(Object.keys(eventActions)));
});
