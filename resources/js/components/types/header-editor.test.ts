import { describe, expect, it } from 'vite-plus/test';

import { type HeaderDraft, headerErrors, keyed, withoutEmptyTemplates } from '@/components/types/header-editor';
import { type HeaderProperty, newEntry } from '@/lib/item-header';

const properties: HeaderProperty[] = [{ key: 'name', label: 'Name', kind: 'text', required: true }];
const empty = { title: [], subtitle: [] };
const draft = (...templates: Parameters<typeof keyed>[0][]): HeaderDraft => ({
    subtitle_position: 'below',
    templates: templates.map(keyed),
});

describe('withoutEmptyTemplates', () => {
    it('leaves out the templates without any property, and errors count the others', () => {
        const kept = withoutEmptyTemplates(
            draft(empty, { title: [newEntry('name')], subtitle: [] }, empty, {
                title: [],
                subtitle: [newEntry('name')],
            }),
        );

        expect(kept.templates.map(({ title, subtitle }) => [title.length, subtitle.length])).toEqual([
            [1, 0],
            [0, 1],
        ]);
        expect(headerErrors(kept, properties)).toEqual({
            'header.templates.1.title': 'errors.header_title_required',
        });
    });

    it('still asks for a template when none is left', () => {
        expect(headerErrors(withoutEmptyTemplates(draft(empty)), properties)).toEqual({
            'header.templates': 'errors.header_templates_required',
        });
    });
});
