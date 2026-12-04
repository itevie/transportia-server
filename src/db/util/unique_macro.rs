use std::collections::HashMap;
use std::sync::LazyLock;

pub static ALLOWED_UNIQUE_FILTERS: LazyLock<
    HashMap<&'static str, Vec<(&'static str, &'static str)>>,
> = LazyLock::new(|| {
    HashMap::from([(
        "vehicles",
        vec![
            ("operator_id", "v.operator_id"),
            ("vehicle_type_id", "v.vehicle_type_id"),
            ("livery_id", "v.livery_id"),
        ],
    ),
        (
            "photos",
            vec![
                ("author_id", "p.author_id"),
                ("vehicle_id", "v.id"),
                ("operator_id", "v.operator_id"),
                ("vehicle_type_id", "v.vehicle_type_id"),
                ("livery_id", "v.livery_id"),
                ("train_id", "t.id"),
                ("train_class_id", "t.class_id"),
            ]
            )
    ])
});
