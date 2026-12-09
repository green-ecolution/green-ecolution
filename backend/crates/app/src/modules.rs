use module_kit::module::Module;

/// Every module this build ships. Adding a module means one line here.
pub fn registered() -> Vec<Box<dyn Module>> {
    vec![
        // Inventories first: startup builds and mounts them before the tasks,
        // and the dumped OpenAPI spec follows this order.
        Box::new(bins_server::BinsModule),
        Box::new(trees_server::TreesModule),
        Box::new(irrigation_server::IrrigationModule),
        Box::new(waste_server::WasteModule),
    ]
}

#[cfg(test)]
mod tests {
    use super::registered;

    #[test]
    fn the_registered_seeds_merge_without_conflict() {
        let seeds = server::seeds::merged_seeds(&registered()).unwrap();
        assert!(!seeds.is_empty());
    }
}
