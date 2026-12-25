-- A database as Omnia left it before `2026_12_24_000001_sort_lists`, with an author and two books, for
-- `tests/sort_titles.rs`: `laravel schema:dump` made it, without its comments. The collation and the functions stay
-- after `migrate:fresh`, so they may already exist. Never change it: a migration that this schema stops is one that an
-- installation can't run either.

SET statement_timeout = 0;
SET lock_timeout = 0;
SET idle_in_transaction_session_timeout = 0;
SET transaction_timeout = 0;
SET client_encoding = 'UTF8';
SET standard_conforming_strings = on;
SELECT pg_catalog.set_config('search_path', '', false);
SET check_function_bodies = false;
SET xmloption = content;
SET client_min_messages = warning;
SET row_security = off;

CREATE COLLATION IF NOT EXISTS public.ignore_case_accents (provider = icu, deterministic = false, locale = 'und-u-ks-level1');

CREATE EXTENSION IF NOT EXISTS pg_trgm WITH SCHEMA public;

COMMENT ON EXTENSION pg_trgm IS 'text similarity measurement and index searching based on trigrams';

CREATE OR REPLACE FUNCTION public.search_key(searched text) RETURNS text
    LANGUAGE sql IMMUTABLE STRICT PARALLEL SAFE
    RETURN regexp_replace(replace(replace(replace(translate(lower((NORMALIZE(searched, NFKD) COLLATE pg_c_utf8)), 'đðħłøґςͣͤͥͦͧͨͩͪͫͬͭͮͯ٠١٢٣٤٥٦٧٨٩۰۱۲۳۴۵۶۷۸۹०१२३४५६७८९ͅ'::text, 'ddhloгσaeioucdhmrtvx012345678901234567890123456789'::text), 'æ'::text, 'ae'::text), 'œ'::text, 'oe'::text), 'ß'::text, 'ss'::text), '[^[:alnum:]]+'::text, ''::text, 'g'::text);

CREATE OR REPLACE FUNCTION public.values_search_key("values" jsonb) RETURNS text
    LANGUAGE sql IMMUTABLE STRICT PARALLEL SAFE
    RETURN (SELECT public.search_key(string_agg((jsonb_each.value #>> '{}'::text[]), ' '::text)) AS search_key FROM jsonb_each(values_search_key."values") jsonb_each(key, value) WHERE (jsonb_typeof(jsonb_each.value) = 'string'::text));

SET default_tablespace = '';

SET default_table_access_method = heap;

CREATE TABLE public.activity_log (
    id bigint NOT NULL,
    log_name character varying(255),
    description text NOT NULL,
    subject_type character varying(255),
    subject_id character varying(255),
    causer_type character varying(255),
    causer_id character varying(255),
    event character varying(255),
    attribute_changes json NOT NULL,
    properties json NOT NULL,
    created_at timestamp(6) without time zone,
    updated_at timestamp(6) without time zone
);

CREATE SEQUENCE public.activity_log_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;

ALTER SEQUENCE public.activity_log_id_seq OWNED BY public.activity_log.id;

CREATE TABLE public.cache (
    key character varying(255) NOT NULL,
    value text NOT NULL,
    expiration timestamp(6) without time zone NOT NULL
);

CREATE TABLE public.cache_locks (
    key character varying(255) NOT NULL,
    owner character varying(255) NOT NULL,
    expiration timestamp(6) without time zone NOT NULL
);

CREATE TABLE public.email_changes (
    id character varying(26) NOT NULL,
    user_id bigint NOT NULL,
    sequence integer NOT NULL,
    old_email character varying(255) NOT NULL,
    new_email character varying(255) NOT NULL,
    hashed_confirm_token character varying(255),
    hashed_revert_token character varying(255),
    created_at timestamp(6) without time zone,
    updated_at timestamp(6) without time zone
);

CREATE TABLE public.entities (
    id character varying(26) NOT NULL,
    entity_type_id character varying(26) NOT NULL,
    "values" jsonb NOT NULL,
    title text COLLATE pg_catalog."und-x-icu",
    created_at timestamp(6) without time zone,
    updated_at timestamp(6) without time zone,
    image jsonb,
    search_key text GENERATED ALWAYS AS (public.values_search_key("values")) STORED,
    title_key text GENERATED ALWAYS AS (public.search_key(title)) STORED
);

CREATE TABLE public.entity_type_properties (
    id character varying(26) NOT NULL,
    entity_type_id character varying(26) NOT NULL,
    label character varying(255) NOT NULL,
    slug character varying(255) NOT NULL,
    kind character varying(255) NOT NULL,
    required boolean NOT NULL,
    "position" integer NOT NULL,
    created_at timestamp(6) without time zone,
    updated_at timestamp(6) without time zone,
    rules jsonb,
    linked_entity_type_id character varying(26),
    multiple boolean DEFAULT false NOT NULL,
    link_value jsonb,
    default_filter character varying(255) DEFAULT 'exactly'::character varying NOT NULL,
    filterable boolean DEFAULT true NOT NULL
);

CREATE TABLE public.entity_types (
    id character varying(26) NOT NULL,
    singular character varying(255) NOT NULL,
    plural character varying(255) NOT NULL,
    gender character varying(255) NOT NULL,
    slug character varying(255) NOT NULL,
    "position" integer NOT NULL,
    header jsonb NOT NULL,
    layout jsonb,
    created_at timestamp(6) without time zone,
    updated_at timestamp(6) without time zone,
    allows_image boolean DEFAULT false NOT NULL
);

CREATE TABLE public.failed_jobs (
    id bigint NOT NULL,
    job_id character varying(36) NOT NULL,
    connection character varying(255) NOT NULL,
    queue character varying(255) NOT NULL,
    payload text NOT NULL,
    error text NOT NULL,
    failed_at timestamp(6) without time zone NOT NULL
);

CREATE SEQUENCE public.failed_jobs_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;

ALTER SEQUENCE public.failed_jobs_id_seq OWNED BY public.failed_jobs.id;

CREATE TABLE public.isbn_ranges (
    id bigint NOT NULL,
    ranges jsonb NOT NULL,
    published_at timestamp(6) without time zone NOT NULL,
    created_at timestamp(6) without time zone,
    updated_at timestamp(6) without time zone
);

CREATE SEQUENCE public.isbn_ranges_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;

ALTER SEQUENCE public.isbn_ranges_id_seq OWNED BY public.isbn_ranges.id;

CREATE TABLE public.item_type_properties (
    id character varying(26) NOT NULL,
    item_type_id character varying(26) NOT NULL,
    label character varying(255) NOT NULL,
    slug character varying(255) NOT NULL,
    kind character varying(255) NOT NULL,
    required boolean NOT NULL,
    "position" integer NOT NULL,
    created_at timestamp(6) without time zone,
    updated_at timestamp(6) without time zone,
    entity_type_id character varying(26),
    multiple boolean DEFAULT false NOT NULL,
    link_value jsonb,
    rules jsonb,
    shared_property_id character varying(26),
    default_filter character varying(255) DEFAULT 'exactly'::character varying NOT NULL,
    filterable boolean DEFAULT true NOT NULL
);

CREATE TABLE public.item_types (
    id character varying(26) NOT NULL,
    singular character varying(255) NOT NULL,
    plural character varying(255) NOT NULL,
    gender character varying(255) NOT NULL,
    slug character varying(255) NOT NULL,
    "position" integer NOT NULL,
    created_at timestamp(6) without time zone,
    updated_at timestamp(6) without time zone,
    header jsonb NOT NULL,
    layout jsonb
);

CREATE TABLE public.items (
    id character varying(26) NOT NULL,
    user_id bigint NOT NULL,
    item_type_id character varying(26) NOT NULL,
    "values" jsonb NOT NULL,
    created_at timestamp(6) without time zone,
    updated_at timestamp(6) without time zone,
    image jsonb,
    search_key text GENERATED ALWAYS AS (public.values_search_key("values")) STORED
);

CREATE TABLE public.job_batch_jobs (
    batch_id character varying(36) NOT NULL,
    job_id character varying(36) NOT NULL,
    status character varying(16) NOT NULL
);

CREATE TABLE public.job_batches (
    id character varying(36) NOT NULL,
    name character varying(255),
    total_jobs integer NOT NULL,
    pending_jobs integer NOT NULL,
    failed_jobs integer NOT NULL,
    options text NOT NULL,
    created_at timestamp(6) without time zone NOT NULL,
    cancelled_at timestamp(6) without time zone,
    finished_at timestamp(6) without time zone
);

CREATE TABLE public.jobs (
    id bigint NOT NULL,
    queue character varying(255) NOT NULL,
    payload text NOT NULL,
    attempts integer DEFAULT 0 NOT NULL,
    reserved_at timestamp(6) without time zone,
    available_at timestamp(6) without time zone NOT NULL,
    created_at timestamp(6) without time zone NOT NULL
);

CREATE SEQUENCE public.jobs_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;

ALTER SEQUENCE public.jobs_id_seq OWNED BY public.jobs.id;

CREATE TABLE public.migrations (
    id integer NOT NULL,
    migration character varying(255) NOT NULL,
    batch integer NOT NULL
);

CREATE SEQUENCE public.migrations_id_seq
    AS integer
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;

ALTER SEQUENCE public.migrations_id_seq OWNED BY public.migrations.id;

CREATE TABLE public.model_has_permissions (
    permission_id bigint NOT NULL,
    model_type character varying(255) NOT NULL,
    model_id bigint NOT NULL
);

CREATE TABLE public.model_has_roles (
    role_id bigint NOT NULL,
    model_type character varying(255) NOT NULL,
    model_id bigint NOT NULL
);

CREATE TABLE public.permissions (
    id bigint NOT NULL,
    name character varying(255) NOT NULL,
    guard_name character varying(255) NOT NULL,
    created_at timestamp(6) without time zone,
    updated_at timestamp(6) without time zone
);

CREATE SEQUENCE public.permissions_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;

ALTER SEQUENCE public.permissions_id_seq OWNED BY public.permissions.id;

CREATE TABLE public.role_has_permissions (
    role_id bigint NOT NULL,
    permission_id bigint NOT NULL
);

CREATE TABLE public.roles (
    id bigint NOT NULL,
    name character varying(255) NOT NULL,
    guard_name character varying(255) NOT NULL,
    created_at timestamp(6) without time zone,
    updated_at timestamp(6) without time zone
);

CREATE SEQUENCE public.roles_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;

ALTER SEQUENCE public.roles_id_seq OWNED BY public.roles.id;

CREATE TABLE public.sessions (
    id character varying(255) NOT NULL,
    user_id bigint,
    ip_address character varying(45),
    user_agent text,
    payload text NOT NULL,
    last_activity timestamp(6) without time zone NOT NULL
);

CREATE TABLE public.settings (
    id bigint NOT NULL,
    locale character varying(255) DEFAULT 'en'::character varying NOT NULL,
    setup_token text,
    google_client_id character varying(255),
    google_client_secret text,
    google_domain character varying(255),
    created_at timestamp(6) without time zone,
    updated_at timestamp(6) without time zone
);

CREATE SEQUENCE public.settings_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;

ALTER SEQUENCE public.settings_id_seq OWNED BY public.settings.id;

CREATE TABLE public.shared_properties (
    id character varying(26) NOT NULL,
    label character varying(255) NOT NULL,
    slug character varying(255) NOT NULL,
    kind character varying(255) NOT NULL,
    entity_type_id character varying(26),
    multiple boolean DEFAULT false NOT NULL,
    link_value jsonb,
    rules jsonb,
    created_at timestamp(6) without time zone,
    updated_at timestamp(6) without time zone,
    default_filter character varying(255) DEFAULT 'exactly'::character varying NOT NULL,
    filterable boolean DEFAULT true NOT NULL
);

CREATE TABLE public.users (
    id bigint NOT NULL,
    name character varying(255) NOT NULL,
    email character varying(255) NOT NULL,
    email_verified_at timestamp(6) without time zone,
    password character varying(255),
    provider character varying(255),
    provider_id character varying(255),
    remember_token character varying(100),
    created_at timestamp(6) without time zone,
    updated_at timestamp(6) without time zone,
    theme character varying(255) DEFAULT 'system'::character varying NOT NULL
);

CREATE SEQUENCE public.users_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;

ALTER SEQUENCE public.users_id_seq OWNED BY public.users.id;

ALTER TABLE ONLY public.activity_log ALTER COLUMN id SET DEFAULT nextval('public.activity_log_id_seq'::regclass);

ALTER TABLE ONLY public.failed_jobs ALTER COLUMN id SET DEFAULT nextval('public.failed_jobs_id_seq'::regclass);

ALTER TABLE ONLY public.isbn_ranges ALTER COLUMN id SET DEFAULT nextval('public.isbn_ranges_id_seq'::regclass);

ALTER TABLE ONLY public.jobs ALTER COLUMN id SET DEFAULT nextval('public.jobs_id_seq'::regclass);

ALTER TABLE ONLY public.migrations ALTER COLUMN id SET DEFAULT nextval('public.migrations_id_seq'::regclass);

ALTER TABLE ONLY public.permissions ALTER COLUMN id SET DEFAULT nextval('public.permissions_id_seq'::regclass);

ALTER TABLE ONLY public.roles ALTER COLUMN id SET DEFAULT nextval('public.roles_id_seq'::regclass);

ALTER TABLE ONLY public.settings ALTER COLUMN id SET DEFAULT nextval('public.settings_id_seq'::regclass);

ALTER TABLE ONLY public.users ALTER COLUMN id SET DEFAULT nextval('public.users_id_seq'::regclass);

ALTER TABLE ONLY public.activity_log
    ADD CONSTRAINT activity_log_pkey PRIMARY KEY (id);

ALTER TABLE ONLY public.cache_locks
    ADD CONSTRAINT cache_locks_pkey PRIMARY KEY (key);

ALTER TABLE ONLY public.cache
    ADD CONSTRAINT cache_pkey PRIMARY KEY (key);

ALTER TABLE ONLY public.email_changes
    ADD CONSTRAINT email_changes_pkey PRIMARY KEY (id);

ALTER TABLE ONLY public.email_changes
    ADD CONSTRAINT email_changes_user_id_sequence_unique UNIQUE (user_id, sequence);

ALTER TABLE ONLY public.entities
    ADD CONSTRAINT entities_pkey PRIMARY KEY (id);

ALTER TABLE ONLY public.entity_type_properties
    ADD CONSTRAINT entity_type_properties_entity_type_id_slug_unique UNIQUE (entity_type_id, slug) DEFERRABLE INITIALLY DEFERRED;

ALTER TABLE ONLY public.entity_type_properties
    ADD CONSTRAINT entity_type_properties_pkey PRIMARY KEY (id);

ALTER TABLE ONLY public.entity_types
    ADD CONSTRAINT entity_types_pkey PRIMARY KEY (id);

ALTER TABLE ONLY public.entity_types
    ADD CONSTRAINT entity_types_slug_unique UNIQUE (slug);

ALTER TABLE ONLY public.failed_jobs
    ADD CONSTRAINT failed_jobs_job_id_unique UNIQUE (job_id);

ALTER TABLE ONLY public.failed_jobs
    ADD CONSTRAINT failed_jobs_pkey PRIMARY KEY (id);

ALTER TABLE ONLY public.isbn_ranges
    ADD CONSTRAINT isbn_ranges_pkey PRIMARY KEY (id);

ALTER TABLE ONLY public.item_type_properties
    ADD CONSTRAINT item_type_properties_item_type_id_slug_unique UNIQUE (item_type_id, slug) DEFERRABLE INITIALLY DEFERRED;

ALTER TABLE ONLY public.item_type_properties
    ADD CONSTRAINT item_type_properties_pkey PRIMARY KEY (id);

ALTER TABLE ONLY public.item_type_properties
    ADD CONSTRAINT item_type_properties_shared_property_id_item_type_id_unique UNIQUE (shared_property_id, item_type_id);

ALTER TABLE ONLY public.item_types
    ADD CONSTRAINT item_types_pkey PRIMARY KEY (id);

ALTER TABLE ONLY public.item_types
    ADD CONSTRAINT item_types_slug_unique UNIQUE (slug);

ALTER TABLE ONLY public.items
    ADD CONSTRAINT items_pkey PRIMARY KEY (id);

ALTER TABLE ONLY public.job_batch_jobs
    ADD CONSTRAINT job_batch_jobs_pkey PRIMARY KEY (batch_id, job_id);

ALTER TABLE ONLY public.job_batches
    ADD CONSTRAINT job_batches_pkey PRIMARY KEY (id);

ALTER TABLE ONLY public.jobs
    ADD CONSTRAINT jobs_pkey PRIMARY KEY (id);

ALTER TABLE ONLY public.migrations
    ADD CONSTRAINT migrations_pkey PRIMARY KEY (id);

ALTER TABLE ONLY public.model_has_permissions
    ADD CONSTRAINT model_has_permissions_pkey PRIMARY KEY (permission_id, model_id, model_type);

ALTER TABLE ONLY public.model_has_roles
    ADD CONSTRAINT model_has_roles_pkey PRIMARY KEY (role_id, model_id, model_type);

ALTER TABLE ONLY public.permissions
    ADD CONSTRAINT permissions_name_guard_name_unique UNIQUE (name, guard_name);

ALTER TABLE ONLY public.permissions
    ADD CONSTRAINT permissions_pkey PRIMARY KEY (id);

ALTER TABLE ONLY public.role_has_permissions
    ADD CONSTRAINT role_has_permissions_pkey PRIMARY KEY (permission_id, role_id);

ALTER TABLE ONLY public.roles
    ADD CONSTRAINT roles_name_guard_name_unique UNIQUE (name, guard_name);

ALTER TABLE ONLY public.roles
    ADD CONSTRAINT roles_pkey PRIMARY KEY (id);

ALTER TABLE ONLY public.sessions
    ADD CONSTRAINT sessions_pkey PRIMARY KEY (id);

ALTER TABLE ONLY public.settings
    ADD CONSTRAINT settings_pkey PRIMARY KEY (id);

ALTER TABLE ONLY public.shared_properties
    ADD CONSTRAINT shared_properties_pkey PRIMARY KEY (id);

ALTER TABLE ONLY public.users
    ADD CONSTRAINT users_email_unique UNIQUE (email);

ALTER TABLE ONLY public.users
    ADD CONSTRAINT users_pkey PRIMARY KEY (id);

ALTER TABLE ONLY public.users
    ADD CONSTRAINT users_provider_provider_id_unique UNIQUE (provider, provider_id);

CREATE INDEX activity_log_causer_type_causer_id_index ON public.activity_log USING btree (causer_type, causer_id);

CREATE INDEX activity_log_created_at_index ON public.activity_log USING btree (created_at);

CREATE INDEX activity_log_log_name_index ON public.activity_log USING btree (log_name);

CREATE INDEX activity_log_subject_type_subject_id_index ON public.activity_log USING btree (subject_type, subject_id);

CREATE INDEX cache_expiration_index ON public.cache USING btree (expiration);

CREATE INDEX cache_locks_expiration_index ON public.cache_locks USING btree (expiration);

CREATE INDEX entities_entity_type_id_title_id_index ON public.entities USING btree (entity_type_id, title, id);

CREATE INDEX entities_search_key_index ON public.entities USING gin (search_key public.gin_trgm_ops);

CREATE INDEX entities_title_key_index ON public.entities USING gin (title_key public.gin_trgm_ops);

CREATE INDEX entities_values_index ON public.entities USING gin ("values");

CREATE INDEX failed_jobs_connection_queue_failed_at_index ON public.failed_jobs USING btree (connection, queue, failed_at);

CREATE INDEX items_search_key_index ON public.items USING gin (search_key public.gin_trgm_ops);

CREATE INDEX items_user_id_created_at_id_index ON public.items USING btree (user_id, created_at, id);

CREATE INDEX items_user_id_item_type_id_created_at_id_index ON public.items USING btree (user_id, item_type_id, created_at, id);

CREATE INDEX items_values_index ON public.items USING gin ("values");

CREATE INDEX jobs_queue_id_index ON public.jobs USING btree (queue, id);

CREATE INDEX model_has_permissions_model_id_model_type_index ON public.model_has_permissions USING btree (model_id, model_type);

CREATE INDEX model_has_roles_model_id_model_type_index ON public.model_has_roles USING btree (model_id, model_type);

CREATE INDEX sessions_last_activity_index ON public.sessions USING btree (last_activity);

CREATE INDEX sessions_user_id_index ON public.sessions USING btree (user_id);

ALTER TABLE ONLY public.email_changes
    ADD CONSTRAINT email_changes_user_id_foreign FOREIGN KEY (user_id) REFERENCES public.users(id) ON DELETE CASCADE;

ALTER TABLE ONLY public.entities
    ADD CONSTRAINT entities_entity_type_id_foreign FOREIGN KEY (entity_type_id) REFERENCES public.entity_types(id) ON DELETE CASCADE;

ALTER TABLE ONLY public.entity_type_properties
    ADD CONSTRAINT entity_type_properties_entity_type_id_foreign FOREIGN KEY (entity_type_id) REFERENCES public.entity_types(id) ON DELETE CASCADE;

ALTER TABLE ONLY public.entity_type_properties
    ADD CONSTRAINT entity_type_properties_linked_entity_type_id_foreign FOREIGN KEY (linked_entity_type_id) REFERENCES public.entity_types(id);

ALTER TABLE ONLY public.item_type_properties
    ADD CONSTRAINT item_type_properties_entity_type_id_foreign FOREIGN KEY (entity_type_id) REFERENCES public.entity_types(id);

ALTER TABLE ONLY public.item_type_properties
    ADD CONSTRAINT item_type_properties_item_type_id_foreign FOREIGN KEY (item_type_id) REFERENCES public.item_types(id) ON DELETE CASCADE;

ALTER TABLE ONLY public.item_type_properties
    ADD CONSTRAINT item_type_properties_shared_property_id_foreign FOREIGN KEY (shared_property_id) REFERENCES public.shared_properties(id);

ALTER TABLE ONLY public.items
    ADD CONSTRAINT items_item_type_id_foreign FOREIGN KEY (item_type_id) REFERENCES public.item_types(id) ON DELETE CASCADE;

ALTER TABLE ONLY public.items
    ADD CONSTRAINT items_user_id_foreign FOREIGN KEY (user_id) REFERENCES public.users(id) ON DELETE CASCADE;

ALTER TABLE ONLY public.model_has_permissions
    ADD CONSTRAINT model_has_permissions_permission_id_foreign FOREIGN KEY (permission_id) REFERENCES public.permissions(id) ON DELETE CASCADE;

ALTER TABLE ONLY public.model_has_roles
    ADD CONSTRAINT model_has_roles_role_id_foreign FOREIGN KEY (role_id) REFERENCES public.roles(id) ON DELETE CASCADE;

ALTER TABLE ONLY public.role_has_permissions
    ADD CONSTRAINT role_has_permissions_permission_id_foreign FOREIGN KEY (permission_id) REFERENCES public.permissions(id) ON DELETE CASCADE;

ALTER TABLE ONLY public.role_has_permissions
    ADD CONSTRAINT role_has_permissions_role_id_foreign FOREIGN KEY (role_id) REFERENCES public.roles(id) ON DELETE CASCADE;

ALTER TABLE ONLY public.shared_properties
    ADD CONSTRAINT shared_properties_entity_type_id_foreign FOREIGN KEY (entity_type_id) REFERENCES public.entity_types(id);

SET statement_timeout = 0;
SET lock_timeout = 0;
SET idle_in_transaction_session_timeout = 0;
SET transaction_timeout = 0;
SET client_encoding = 'UTF8';
SET standard_conforming_strings = on;
SELECT pg_catalog.set_config('search_path', '', false);
SET check_function_bodies = false;
SET xmloption = content;
SET client_min_messages = warning;
SET row_security = off;

COPY public.migrations (id, migration, batch) FROM stdin;
1	0001_01_01_000000_create_users_table	1
2	0001_01_01_000001_create_sessions_table	1
3	0001_01_01_000002_create_cache_table	1
4	0001_01_01_000003_create_jobs_table	1
5	2026_11_30_000000_create_activity_log	1
6	2026_12_19_000000_create_settings_table	1
7	2026_12_19_000001_create_item_types_table	1
8	2026_12_19_000002_create_email_changes_table	1
9	2026_12_20_000000_create_permission_tables	1
10	2026_12_20_000001_create_view_activity_log_permission	1
11	2026_12_20_000002_add_header_to_item_types	1
12	2026_12_20_000003_create_items_table	1
13	2026_12_21_000000_add_layout_to_item_types	1
14	2026_12_21_000001_add_theme_to_users	1
15	2026_12_21_000002_create_entity_types_table	1
16	2026_12_21_000003_create_manage_entity_types_permission	1
17	2026_12_21_000004_create_entities_table	1
18	2026_12_21_000005_add_entity_to_item_type_properties	1
19	2026_12_21_000006_add_image_to_items	1
20	2026_12_21_000007_add_image_to_entities	1
21	2026_12_22_000000_add_link_value_to_item_type_properties	1
22	2026_12_22_000001_add_rules_to_properties	1
23	2026_12_22_000002_create_shared_properties_table	1
24	2026_12_22_000003_link_entity_types_to_entity_types	1
25	2026_12_23_000000_add_default_filter_to_properties	1
26	2026_12_23_000001_delete_activities_no_longer_recorded	1
27	2026_12_23_000002_add_filterable_to_properties	1
28	2026_12_23_000003_create_isbn_ranges_table	1
29	2026_12_24_000000_index_lists_and_searches	1
\.

SELECT pg_catalog.setval('public.migrations_id_seq', 29, true);

INSERT INTO public.users (id, name, email, created_at, updated_at)
VALUES (1, 'Ada', 'ada@example.com', now(), now());
SELECT pg_catalog.setval('public.users_id_seq', 1);

INSERT INTO public.entity_types (id, singular, plural, gender, slug, "position", header, created_at, updated_at)
VALUES ('01k00000000000000000000001', 'Author', 'Authors', 'masculine', 'authors', 0,
        '{"subtitle_position": "below", "templates": [{"subtitle": [], "title": [
            {"property": "01k00000000000000000000002", "prefix": "", "suffix": ""}]}]}', now(), now());
INSERT INTO public.entity_type_properties
    (id, entity_type_id, label, slug, kind, required, "position", created_at, updated_at)
VALUES ('01k00000000000000000000002', '01k00000000000000000000001', 'Name', 'name', 'text', true, 0, now(), now());
INSERT INTO public.entities (id, entity_type_id, "values", title, created_at, updated_at)
VALUES ('01k00000000000000000000003', '01k00000000000000000000001',
        '{"01k00000000000000000000002": "Frank Herbert"}', 'Frank Herbert', now(), now());

INSERT INTO public.item_types (id, singular, plural, gender, slug, "position", header, created_at, updated_at)
VALUES ('01k00000000000000000000004', 'Book', 'Books', 'masculine', 'books', 0,
        '{"subtitle_position": "below", "templates": [
            {"title": [{"property": "01k00000000000000000000005", "prefix": "", "suffix": ""}],
             "subtitle": [{"property": "01k00000000000000000000006", "prefix": "", "suffix": ""}]},
            {"title": [{"property": "01k00000000000000000000005", "prefix": "", "suffix": ""}], "subtitle": []}]}',
        now(), now());
INSERT INTO public.item_type_properties
    (id, item_type_id, label, slug, kind, required, "position", entity_type_id, created_at, updated_at)
VALUES ('01k00000000000000000000005', '01k00000000000000000000004', 'Title', 'title', 'text', true, 0, NULL, now(), now()),
       ('01k00000000000000000000006', '01k00000000000000000000004', 'Author', 'author', 'entity', false, 1,
        '01k00000000000000000000001', now(), now());
INSERT INTO public.items (id, user_id, item_type_id, "values", created_at, updated_at)
VALUES ('01k00000000000000000000007', 1, '01k00000000000000000000004',
        '{"01k00000000000000000000005": "Dune, Tome 10", "01k00000000000000000000006": ["01k00000000000000000000003"]}',
        now(), now()),
       ('01k00000000000000000000008', 1, '01k00000000000000000000004',
        '{"01k00000000000000000000005": "Dune, Tome 9"}', now(), now());
