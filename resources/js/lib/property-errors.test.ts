import { describe, expect, it } from 'vite-plus/test';

import { propertiesErrorFields, propertiesErrors, sharedErrors } from '@/lib/property-errors';

describe('propertiesErrors', () => {
    it('shows the error of a validation rule under the list too', () => {
        expect(propertiesErrors({ 'validation.0.properties': 'errors.rule_two_properties' })).toEqual({
            error: 'errors.rule_two_properties',
            refusal: undefined,
        });
    });

    it('sends a refusal to the dialog', () => {
        expect(propertiesErrors({ properties: 'errors.property_in_use' })).toEqual({
            error: undefined,
            refusal: 'errors.property_in_use',
        });
        expect(propertiesErrors({ 'properties.2.kind': 'errors.property_in_use' }).refusal).toBe(
            'errors.property_in_use',
        );
        expect(propertiesErrors({ properties: 'errors.header_title_emptied' }).refusal).toBe(
            'errors.header_title_emptied',
        );
    });

    it('keeps other errors under the list, the list’s own first', () => {
        expect(propertiesErrors({ 'properties.1.slug': 'errors.slug_taken' })).toEqual({
            error: 'errors.slug_taken',
            refusal: undefined,
        });
        expect(
            propertiesErrors({ 'properties.1.slug': 'errors.slug_taken', properties: 'errors.properties_required' })
                .error,
        ).toBe('errors.properties_required');
    });

    it('ignores the errors of other fields', () => {
        expect(propertiesErrors({ slug: 'errors.slug_taken', singular: 'errors.required' })).toEqual({
            error: undefined,
            refusal: undefined,
        });
    });
});

describe('propertiesErrorFields', () => {
    it('gives every error about the properties, the list’s and its entries’', () => {
        expect(
            propertiesErrorFields({
                properties: 'errors.properties_required',
                'properties.1.slug': 'errors.slug_taken',
                singular: 'errors.required',
            }),
        ).toEqual(['properties', 'properties.1.slug']);
    });
});

describe('sharedErrors', () => {
    it('sends what the types prevent to the dialog, and the rest under the fields', () => {
        expect(
            sharedErrors({
                'property.kind': 'errors.shared_property_in_use?names=Books',
                'property.slug': 'errors.slug_taken_in?names=Films',
            }),
        ).toEqual({
            fields: { slug: 'errors.slug_taken_in?names=Films' },
            refusal: { field: 'kind', message: 'errors.shared_property_in_use?names=Books' },
            losingValues: undefined,
        });
    });

    it('sends a precision that the dates of items prevent to the dialog', () => {
        const message = 'errors.shared_property_precision?names=Books';

        expect(sharedErrors({ 'property.link_value.rules.precision': message })).toMatchObject({
            fields: {},
            refusal: { field: 'link_value.rules.precision', message },
        });
    });

    it('keeps an entity type left out under its field', () => {
        expect(sharedErrors({ 'property.entity_type_id': 'errors.required' })).toMatchObject({
            fields: { entity_type_id: 'errors.required' },
            refusal: undefined,
        });
    });

    it('reads how many items would lose values', () => {
        expect(sharedErrors({ link_values: '12' })).toMatchObject({ fields: {}, losingValues: 12 });
    });
});
