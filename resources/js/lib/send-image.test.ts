import { expect, it } from 'vite-plus/test';

import { answerOf } from '@/lib/send-image';

it('reads the image that the server kept, or why it refused it', () => {
    expect(answerOf(200, '{"id":"a","width":8,"height":6}')).toEqual({ image: { id: 'a', width: 8, height: 6 } });
    expect(answerOf(422, '{"message":"","errors":{"image":["errors.image_type"]}}')).toEqual({
        error: 'errors.image_type',
    });
});

it('only says that it failed for any other answer', () => {
    for (const [status, text] of [
        [419, '{"message":"Page expired"}'],
        [413, '<html>'],
        [500, ''],
        [200, 'null'],
        [422, '{"errors":{}}'],
    ] as const) {
        expect(answerOf(status, text)).toEqual({ error: 'errors.image_not_sent' });
    }
});
