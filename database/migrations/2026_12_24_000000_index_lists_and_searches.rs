use laravel::db::Transaction;

/// What keeps long lists fast: indexes that hold everything the counts and the order of the items need, and the texts
/// of the items and the entities as a search compares them, under a trigram index. See `docs/items.md#speed`.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    for statement in [
        "CREATE EXTENSION IF NOT EXISTS pg_trgm",
        // Two texts equal under `ignore_case_accents` have the same key, but not the reverse: a key only narrows a
        // search down. NFKD separates the accents from their letters; `translate` and `replace` handle the letters it
        // leaves whole, the small letters written above others, and the Arabic, Persian and Devanagari digits. The
        // last character, the iota under a Greek vowel, is dropped.
        r"CREATE FUNCTION search_key(searched text) RETURNS text
          LANGUAGE sql IMMUTABLE STRICT PARALLEL SAFE
          RETURN regexp_replace(
              replace(replace(replace(
                  translate(
                      lower(normalize(searched, NFKD) COLLATE pg_c_utf8),
                      U&'\0111\00F0\0127\0142\00F8\0491\03C2\0363\0364\0365\0366\0367\0368\0369\036A\036B\036C\036D\036E\036F\0660\0661\0662\0663\0664\0665\0666\0667\0668\0669\06F0\06F1\06F2\06F3\06F4\06F5\06F6\06F7\06F8\06F9\0966\0967\0968\0969\096A\096B\096C\096D\096E\096F\0345',
                      U&'ddhlo\0433\03C3aeioucdhmrtvx012345678901234567890123456789'
                  ),
                  U&'\00E6', 'ae'), U&'\0153', 'oe'), U&'\00DF', 'ss'),
              '[^[:alnum:]]+', '', 'g'
          )",
        r#"CREATE FUNCTION values_search_key("values" jsonb) RETURNS text
           LANGUAGE sql IMMUTABLE STRICT PARALLEL SAFE
           RETURN (
               SELECT search_key(string_agg(value #>> '{}', ' '))
               FROM jsonb_each("values")
               WHERE jsonb_typeof(value) = 'string'
           )"#,
        r#"ALTER TABLE items
           ADD COLUMN search_key text GENERATED ALWAYS AS (values_search_key("values")) STORED"#,
        r#"ALTER TABLE entities
           ADD COLUMN search_key text GENERATED ALWAYS AS (values_search_key("values")) STORED,
           ADD COLUMN title_key text GENERATED ALWAYS AS (search_key(title)) STORED"#,
        "CREATE INDEX items_search_key_index ON items USING gin (search_key gin_trgm_ops)",
        "CREATE INDEX entities_search_key_index ON entities USING gin (search_key gin_trgm_ops)",
        "CREATE INDEX entities_title_key_index ON entities USING gin (title_key gin_trgm_ops)",
        "DROP INDEX items_user_id_created_at_index",
        "CREATE INDEX items_user_id_created_at_id_index ON items (user_id, created_at, id)",
        "CREATE INDEX items_user_id_item_type_id_created_at_id_index ON items (user_id, item_type_id, created_at, id)",
    ] {
        tx.query(statement).statement().await?;
    }

    Ok(())
}
