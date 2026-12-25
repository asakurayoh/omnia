import { renderToStaticMarkup } from 'react-dom/server';
import { describe, expect, it, vi } from 'vite-plus/test';

import { PropertyControl } from '@/components/items/property-control';
import { FieldLabel } from '@/components/ui/field';
import type { PropertyKind } from '@/types';

vi.mock('@inertiajs/react', () => ({ usePage: () => ({ props: { locale: 'en' } }) }));

describe('the label of a field', () => {
    const label = (required?: boolean) =>
        renderToStaticMarkup(
            <FieldLabel htmlFor="title" required={required}>
                Title
            </FieldLabel>,
        );

    it('has a mark beside it when the field is required, which the keyboard and screen readers skip', () => {
        const [, inLabel, after] = /<label[^>]*>(.*)<\/label>(.*)/s.exec(label(true))!;
        const mark = /<button[^>]*>\*<\/button>/.exec(after)?.[0];

        expect(inLabel).toBe('Title');
        expect(mark).toContain('aria-hidden="true"');
        expect(mark).toContain('tabindex="-1"');
    });

    it('is alone when the field may stay empty', () => {
        expect(label()).not.toContain('<button');
        expect(label(false)).toBe(label());
    });
});

describe('the control of a property', () => {
    const control = (kind: Exclude<PropertyKind, 'url' | 'entity' | 'gallery'>, required: boolean) =>
        renderToStaticMarkup(
            <PropertyControl
                property={{ kind, required }}
                id="field"
                name="field"
                value={null}
                onChange={() => {}}
                onEdit={() => {}}
                invalid={false}
            />,
        );

    it.each(['text', 'long_text', 'number', 'boolean'] as const)('says that a %s is required', (kind) => {
        expect(control(kind, true)).toContain('aria-required="true"');
        expect(control(kind, false)).not.toContain('aria-required="true"');
    });

    it('says that a date is required in the description of its button', () => {
        expect(control('date', true)).toContain('aria-describedby="field-required"');
        expect(control('date', true)).toContain('<span id="field-required" hidden="">Required</span>');
        expect(control('date', false)).not.toContain('Required');
    });
});
