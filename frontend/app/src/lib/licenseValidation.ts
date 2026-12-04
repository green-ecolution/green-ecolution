import type { TFunction } from 'i18next'
import { DrivingLicense } from '@green-ecolution/backend-client'
import type { User, Vehicle } from '@green-ecolution/module-kit/api/backendApi'

// Keep in sync with the backend: `DrivingLicense::satisfies` in the domain crate.
export function licenseSatisfies(held: DrivingLicense, required: DrivingLicense): boolean {
  if (held === required) {
    return true
  }
  switch (held) {
    case DrivingLicense.Be:
      return required === DrivingLicense.B
    case DrivingLicense.C:
      return required === DrivingLicense.B
    case DrivingLicense.Ce:
      return (
        required === DrivingLicense.B ||
        required === DrivingLicense.Be ||
        required === DrivingLicense.C
      )
    default:
      return false
  }
}

// Not a component: the caller passes its own scoped `t` (see clusterStatusReason.ts
// for the same shape) rather than this module reaching for `getI18n()`.
export function validateDriverLicenses(
  driverIds: string[],
  users: User[],
  transporters: Vehicle[],
  trailers: Vehicle[],
  transporterId: string | undefined,
  trailerId: string | undefined,
  t: TFunction<'plan'>,
): { valid: boolean; message?: string } {
  if (!driverIds || driverIds.length === 0) {
    return { valid: true }
  }

  const requiredLicenses: DrivingLicense[] = []

  if (transporterId !== undefined && transporterId !== '' && transporterId !== '-1') {
    const transporter = transporters.find((t) => t.id === transporterId)
    if (transporter) {
      requiredLicenses.push(transporter.drivingLicense)
    }
  }

  if (trailerId !== undefined && trailerId !== '' && trailerId !== '-1') {
    const trailer = trailers.find((t) => t.id === trailerId)
    if (trailer) {
      requiredLicenses.push(trailer.drivingLicense)
    }
  }

  if (requiredLicenses.length === 0) {
    return { valid: true }
  }

  const selectedUsers = users.filter((u) => driverIds.includes(u.id))
  const hasQualifiedDriver = selectedUsers.some((user) =>
    requiredLicenses.every((required: DrivingLicense) =>
      user.drivingLicenses.some((held: DrivingLicense) => licenseSatisfies(held, required)),
    ),
  )

  if (!hasQualifiedDriver) {
    return {
      valid: false,
      message: t('form.noQualifiedDriverError'),
    }
  }

  return { valid: true }
}
