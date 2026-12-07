import { describe, it, expect, vi } from 'vitest'
import { render, screen } from '@green-ecolution/module-kit/testing/utils'
import type { SettingFieldsDraft } from '@green-ecolution/module-kit/modules/settingFields'
import { wasteSettingFields, wasteSettingsSection } from './settingsSection'

const translatorModules = vi.hoisted(() => [] as (string | undefined)[])

// The module's validation keys are unique, so the text alone would be found even
// without the module key; the lookup order is what the key controls.
vi.mock('@green-ecolution/module-kit/lib/i18n/validation', async (importOriginal) => {
  const original =
    await importOriginal<typeof import('@green-ecolution/module-kit/lib/i18n/validation')>()
  return {
    ...original,
    useIssueTranslator: (module?: string) => {
      translatorModules.push(module)
      return original.useIssueTranslator(module)
    },
  }
})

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

  it('words a range error with the module text', async () => {
    const { Section } = wasteSettingsSection
    const invalid: SettingFieldsDraft = {
      ...draft,
      valid: false,
      texts: { fullThreshold: '0' },
      issues: { fullThreshold: wasteSettingFields[0].validate(0) },
    }
    render(<Section draft={invalid} locked={false} />)

    expect(translatorModules).toContain('waste')
    expect(await screen.findByRole('spinbutton', { name: /voll/i })).toHaveAccessibleDescription(
      /^Voll-Schwelle muss zwischen 1 und 100 Prozent liegen\./,
    )
  })
})
