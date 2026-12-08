import type { ObjectContribution } from './types'

/** Fixes the state type of a contribution; the manifest list holds them as `ObjectContribution`. */
export function defineObjectContribution<S>(
  contribution: ObjectContribution<S>,
): ObjectContribution {
  // A component taking `S` is not assignable where `unknown` is expected, but the slots only get this contribution's own states.
  return contribution as ObjectContribution
}
