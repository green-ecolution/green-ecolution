import { describe, it, expect } from 'vitest'
import { render, screen } from '@green-ecolution/module-kit/testing/utils'
import type { SettingFieldsDraft } from '@green-ecolution/module-kit/modules/settingFields'
import { wasteSettingsSection } from './settingsSection'

const draft: SettingFieldsDraft = {
  loading: false,
  loadError: null,
  dirty: false,
  valid: true,
  reset: () => undefined,
  save: () => Promise.resolve(),
  values: { full_threshold: { value: 70, inheritedValue: 80 } },
  texts: { fullThreshold: '70' },
  issues: { fullThreshold: null },
  setText: () => undefined,
}

describe('wasteSettingsSection', () => {
  it('shows the value with its unit and the usual value', async () => {
    const { Section } = wasteSettingsSection
    render(<Section draft={draft} locked={false} />)

    expect(await screen.findByRole('spinbutton', { name: /voll/i })).toHaveValue(70)
    expect(screen.getByText('Prozent')).toBeInTheDocument()
    expect(screen.getByText('Üblich sind 80 Prozent.')).toBeInTheDocument()
  })
})
