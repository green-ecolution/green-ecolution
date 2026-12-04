//! Core tables a module may read in its own SQL. Modules never write a core
//! table, and every other core table stays private to the core.

/// (table, why a module reads it directly instead of through a port)
pub const PUBLISHED_CORE_TABLES: &[(&str, &str)] = &[
    (
        "sensor_attachments",
        "list and detail queries join the sensor of each target in the same statement",
    ),
    (
        "regions",
        "evaluations group a module's plans by the region of their stops",
    ),
    ("vehicles", "evaluations count a module's plans per vehicle"),
    (
        "operation_plans",
        "evaluations and a stop's history filter a module's plans by module, status and date",
    ),
    (
        "operation_plan_vehicles",
        "links a module's plans to the vehicles that served them",
    ),
    (
        "operation_plan_stops",
        "links a module's plans to its stop objects and the amount delivered at each",
    ),
    (
        "operation_plan_users",
        "evaluations count the users assigned to a module's plans",
    ),
];
