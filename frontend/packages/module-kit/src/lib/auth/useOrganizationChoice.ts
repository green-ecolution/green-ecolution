import { useEffect } from 'react'
import {
  useWatch,
  type FieldValues,
  type Path,
  type PathValue,
  type UseFormReturn,
} from 'react-hook-form'
import type { OrganizationResponse } from '@green-ecolution/backend-client'
import type { Permission } from './permissions'
import { useHomeOrganizationId } from './scope/effectiveRoles'
import { useOrganizationsWithPermission } from './useOrganizationsWithPermission'

/**
 * Organizations a new object may be created in, with the home one preselected
 * (else the first candidate).
 *
 * Without `organization:read` the list is empty, nothing is selected and no
 * `organizationId` is sent, so the backend falls back to the caller's own.
 */
export function useOrganizationChoice<F extends FieldValues & { organizationId?: string }>(
  form: UseFormReturn<F>,
  permission: Permission,
): OrganizationResponse[] {
  const organizations = useOrganizationsWithPermission(permission)
  const homeOrganizationId = useHomeOrganizationId()
  const field = 'organizationId' as Path<F>
  const organizationId = useWatch({ control: form.control, name: field })

  useEffect(() => {
    if (organizationId || organizations.length === 0) return
    const own = organizations.find((org) => org.id === homeOrganizationId)
    // A preselection is a default, not an edit. resetField only acts on a registered
    // field, and the picker is not rendered while there is a single organization.
    form.register(field)
    form.resetField(field, {
      defaultValue: (own ?? organizations[0]).id as PathValue<F, Path<F>>,
    })
  }, [organizationId, organizations, homeOrganizationId, form, field])

  return organizations
}
