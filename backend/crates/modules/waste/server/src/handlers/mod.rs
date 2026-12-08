pub mod emptied;
pub mod fill_level;

use std::sync::Arc;

use bins_domain::port::BinDirectory;
use module_kit::events::EventHandler;
use waste_domain::bin_state::{BinStateReader, BinStateWriter};

pub fn all(
    bins: Arc<dyn BinDirectory>,
    states: Arc<dyn BinStateReader>,
    state_writer: Arc<dyn BinStateWriter>,
) -> Vec<Arc<dyn EventHandler>> {
    vec![
        Arc::new(fill_level::FillLevelFromSensor::new(
            bins,
            states.clone(),
            state_writer.clone(),
        )),
        Arc::new(emptied::BinsEmptied::new(states, state_writer)),
    ]
}
