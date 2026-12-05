import type { ReactNode } from 'react'
import { Controller, useFormContext } from 'react-hook-form'
import { useTranslation } from 'react-i18next'
import { Combobox, Label } from '@green-ecolution/ui'
import type { OrganizationResponse } from '@green-ecolution/backend-client'

interface OrganizationFieldProps {
  organizations: OrganizationResponse[]
  hint: string
  /** Replaces the field's own change handler. */
  onChange?: (organizationId: string) => void
  /** Rendered below the hint. */
  children?: ReactNode
}

const OrganizationField = ({ organizations, hint, onChange, children }: OrganizationFieldProps) => {
  const { t } = useTranslation('common')
  const { control } = useFormContext<{ organizationId?: string }>()

  if (organizations.length < 2) return null

  return (
    <Controller
      name="organizationId"
      control={control}
      render={({ field }) => (
        <div className="flex flex-col gap-y-2">
          <Label htmlFor="organizationId">
            {t('organizationField.label')}
            <span className="text-destructive ml-1">*</span>
          </Label>
          <Combobox
            id="organizationId"
            options={organizations.map((org) => ({ value: org.id, label: org.name }))}
            value={field.value}
            // Ignore the empty echo some pickers send on a programmatic change.
            onChange={(value) => value && (onChange ?? field.onChange)(value)}
            placeholder={t('organizationField.placeholder')}
            searchPlaceholder={t('organizationField.searchPlaceholder')}
          />
          <p className="text-sm text-dark-600">{hint}</p>
          {children}
        </div>
      )}
    />
  )
}

export default OrganizationField
