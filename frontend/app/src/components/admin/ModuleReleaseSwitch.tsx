import { useId } from 'react'
import { useTranslation } from 'react-i18next'
import { Switch } from '@green-ecolution/ui'
import type { TenantModuleCell } from './tenantRows'

interface ModuleReleaseSwitchProps {
  moduleLabel: string
  tenantName: string
  cell: TenantModuleCell
  requiredByLabels: string[]
  disabled: boolean
  onChange: (released: boolean) => void
}

const ModuleReleaseSwitch = ({
  moduleLabel,
  tenantName,
  cell,
  requiredByLabels,
  disabled,
  onChange,
}: ModuleReleaseSwitchProps) => {
  const { t } = useTranslation('admin')
  const noteId = useId()
  const carried = requiredByLabels.length > 0
  const tasks = requiredByLabels.join(', ')

  const state = !cell.released
    ? t('tenants.release.hidden', { name: tenantName })
    : cell.enabled
      ? t('tenants.release.enabledByTenant')
      : t('tenants.release.disabledByTenant')

  return (
    <div className="flex flex-col gap-1">
      <div className="flex items-center gap-2.5">
        <Switch
          checked={cell.released}
          disabled={disabled || carried}
          aria-describedby={carried ? noteId : undefined}
          onCheckedChange={onChange}
          aria-label={t('tenants.release.switchLabel', { module: moduleLabel, name: tenantName })}
        />
        <span className="font-bold">
          {cell.released ? t('tenants.release.released') : t('tenants.release.locked')}
        </span>
      </div>
      <span className="text-sm text-dark-600">{state}</span>
      {carried && (
        <span id={noteId} className="flex flex-col text-sm text-dark-600">
          <span>{t('tenants.release.requiredBy', { modules: tasks })}</span>
          {!cell.ownReleased && (
            <span>{t('tenants.release.lockedWithout', { modules: tasks })}</span>
          )}
        </span>
      )}
    </div>
  )
}

export default ModuleReleaseSwitch
