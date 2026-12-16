use crate::helpers::spawn_app;

#[tokio::test]
async fn no_object_carries_the_name_of_a_former_table() {
    let app = spawn_app().await;

    let names: Vec<String> = sqlx::query_scalar(
        "SELECT name FROM (
             SELECT c.conname::text AS name
               FROM pg_constraint c
               JOIN pg_namespace n ON n.oid = c.connamespace
              WHERE n.nspname = 'public' AND c.contype <> 'n'
                AND NOT EXISTS (SELECT 1 FROM pg_depend d
                                 WHERE d.objid = c.oid AND d.deptype = 'e')
             UNION
             SELECT i.indexname::text
               FROM pg_indexes i
               JOIN pg_class k ON k.relname = i.indexname
                              AND k.relnamespace = 'public'::regnamespace
              WHERE i.schemaname = 'public'
                AND NOT EXISTS (SELECT 1 FROM pg_depend d
                                 WHERE d.objid = k.oid AND d.deptype = 'e')
             UNION
             SELECT t.tgname::text
               FROM pg_trigger t
               JOIN pg_class r ON r.oid = t.tgrelid
              WHERE r.relnamespace = 'public'::regnamespace AND NOT t.tgisinternal
         ) names
         WHERE name LIKE '%watering\\_plan%'
            OR name LIKE '%tree\\_cluster%'
            OR name LIKE '%plugin\\_tree\\_ref%'
         ORDER BY name",
    )
    .fetch_all(&app.db_pool)
    .await
    .unwrap();

    assert!(names.is_empty(), "names of former tables: {names:#?}");
}
