import { describe, it, expect } from 'vitest'
import { render, screen } from '@green-ecolution/module-kit/testing/utils'
import type { SettingFieldsDraft } from '@green-ecolution/module-kit/modules/settingFields'
import { irrigationSettingsSection } from './settingsSection'

const draft: SettingFieldsDraft = {
  loading: false,
  loadError: null,
  dirty: false,
  valid: true,
  reset: () => undefined,
  save: () => Promise.resolve(),
  values: {
    water_demand: { value: 120, inheritedValue: 80 },
    just_watered_ttl_secs: { value: 43_200, inheritedValue: 86_400 },
  },
  texts: { waterDemand: '120', justWateredTtlHours: '12' },
  issues: { waterDemand: null, justWateredTtlHours: null },
  setText: () => undefined,
}

describe('irrigationSettingsSection', () => {
  it('shows both fields with value, unit and usual value', async () => {
    const { Section } = irrigationSettingsSection
    render(<Section draft={draft} locked={false} />)

    expect(await screen.findByRole('spinbutton', { name: /Wasserbedarf/i })).toHaveValue(120)
    expect(screen.getByRole('spinbutton', { name: /Frisch gegossen/i })).toHaveValue(12)
    expect(screen.getByText('Liter')).toBeInTheDocument()
    expect(screen.getByText('Stunden')).toBeInTheDocument()
    expect(screen.getByText('Üblich sind 80 Liter.')).toBeInTheDocument()
    expect(screen.getByText('Üblich sind 24 Stunden.')).toBeInTheDocument()
  })
})
