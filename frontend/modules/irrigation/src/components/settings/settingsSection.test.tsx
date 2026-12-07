import { describe, it, expect, vi } from 'vitest'
import { render, screen } from '@green-ecolution/module-kit/testing/utils'
import type { SettingFieldsDraft } from '@green-ecolution/module-kit/modules/settingFields'
import { irrigationSettingFields, irrigationSettingsSection } from './settingsSection'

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

  it('words a range error with the module text', async () => {
    const { Section } = irrigationSettingsSection
    const spec = irrigationSettingFields.find((field) => field.name === 'justWateredTtlHours')!
    const invalid: SettingFieldsDraft = {
      ...draft,
      valid: false,
      texts: { ...draft.texts, justWateredTtlHours: '9999' },
      issues: { ...draft.issues, justWateredTtlHours: spec.validate(9999) },
    }
    render(<Section draft={invalid} locked={false} />)

    expect(translatorModules).toContain('irrigation')
    expect(
      await screen.findByRole('spinbutton', { name: /Frisch gegossen/i }),
    ).toHaveAccessibleDescription(/^Nachwirkzeit muss zwischen 1 und 336 liegen\./)
  })
})
