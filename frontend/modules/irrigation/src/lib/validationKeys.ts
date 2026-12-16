/** Every key the Rust validators of this module can emit; the texts live under `irrigation:validation`. */
export const IRRIGATION_VALIDATION_KEYS = [
  'irrigation.cluster.name.empty',
  'irrigation.cluster.name.tooShort',
  'irrigation.cluster.name.tooLong',
  'irrigation.cluster.address.empty',
  'irrigation.cluster.address.tooShort',
  'irrigation.cluster.address.tooLong',
  'irrigation.cluster.soil_condition.invalidFormat',
  'irrigation.settings.water_demand.outOfRange',
  'irrigation.settings.just_watered_ttl_secs.outOfRange',
] as const satisfies readonly string[]
