import { createElement, lazy, useState } from 'react'
import {
  queryOptions,
  useMutation,
  useQuery,
  useQueryClient,
  type DefaultError,
  type QueryKey,
  type UseQueryOptions,
} from '@tanstack/react-query'
import type { ModuleSettingField } from '@green-ecolution/backend-client'
import type { ValidationIssue } from '@green-ecolution/domain-wasm'
import { defineSettingsSection, numberSetting, type NumberSetting } from './settings'
import type {
  I18nKey,
  ModuleSettingsDraft,
  ModuleSettingsSection,
  ModuleSettingsSectionProps,
} from './types'

// Manifests import this file eagerly: no i18n instance, translating component
// or API client at module level (the section is lazy, the client on demand).

export interface SettingFieldSpec {
  name: string
  /** Key of the value in what the source reads and writes. */
  wireKey: string
  label: I18nKey
  description: I18nKey
  unit: I18nKey
  /** Worded with `{count}` = the inherited value in the shown unit. */
  usual: I18nKey
  /** Takes the value in the shown unit. */
  validate: (shown: number) => ValidationIssue | null
  min: () => number
  max: () => number
  step?: number
  /** Wire units per shown unit, e.g. 3600 for hours shown and seconds sent. */
  scale?: number
}

/** By wire key, in wire units. */
export type SettingFieldValues = Record<string, NumberSetting>

export interface SettingFieldsDraft extends ModuleSettingsDraft {
  values: SettingFieldValues | null
  /** Raw input by field name, so a half-typed number is not coerced. */
  texts: Record<string, string> | null
  issues: Record<string, ValidationIssue | null>
  setText: (name: string, text: string) => void
}

export interface SettingFieldsDraftOptions<TQueryFnData, TQueryKey extends QueryKey> {
  fields: readonly SettingFieldSpec[]
  organizationId: string
  enabled: boolean
  query: UseQueryOptions<TQueryFnData, DefaultError, SettingFieldValues, TQueryKey>
  /** Gets only the changed fields, by wire key in wire units; rejects on failure. */
  save: (changes: Record<string, number>) => Promise<unknown>
}

const scaleOf = (spec: SettingFieldSpec) => spec.scale ?? 1

export const shownValue = (spec: SettingFieldSpec, wire: number): number => wire / scaleOf(spec)

const wireValue = (spec: SettingFieldSpec, text: string): number => {
  const scale = scaleOf(spec)
  return scale === 1 ? Number(text) : Math.round(Number(text) * scale)
}

const textsOf = (fields: readonly SettingFieldSpec[], values: SettingFieldValues) =>
  Object.fromEntries(
    fields.map((spec) => [spec.name, String(shownValue(spec, values[spec.wireKey].value))]),
  )

export interface SettingFieldsStateOptions {
  fields: readonly SettingFieldSpec[]
  organizationId: string
  enabled: boolean
  values: SettingFieldValues | undefined
  error: unknown
  save: (changes: Record<string, number>) => Promise<unknown>
}

export const useSettingFieldsDraft = <TQueryFnData, TQueryKey extends QueryKey>({
  query,
  enabled,
  ...rest
}: SettingFieldsDraftOptions<TQueryFnData, TQueryKey>): SettingFieldsDraft => {
  const { data, error } = useQuery({ ...query, enabled })
  return useSettingFieldsState({ ...rest, enabled, values: data, error })
}

/** The draft over values the caller already reads, for a source that owns its query. */
export const useSettingFieldsState = ({
  fields,
  organizationId,
  enabled,
  values,
  error,
  save,
}: SettingFieldsStateOptions): SettingFieldsDraft => {
  const [texts, setTexts] = useState<Record<string, string> | null>(null)
  const [loadedKey, setLoadedKey] = useState<string | null>(null)
  const valuesKey = values ? JSON.stringify([organizationId, values]) : null

  // Keyed on the content: a refetch hands back a new object, and an identity
  // check would reset the draft while a save is still in flight.
  if (values && valuesKey !== loadedKey) {
    setLoadedKey(valuesKey)
    setTexts(textsOf(fields, values))
  }

  const issues = Object.fromEntries(
    fields.map((spec) => [spec.name, texts ? spec.validate(Number(texts[spec.name])) : null]),
  )
  const valid = Object.values(issues).every((issue) => issue === null)

  // An empty field is `Number('') === 0`, which the validators refuse, so no
  // half-typed value reaches the server.
  const toRequest = (): Record<string, number> | null => {
    if (!texts || !values || !valid) return null
    const changes = Object.fromEntries(
      fields.flatMap((spec) => {
        const value = wireValue(spec, texts[spec.name])
        return value === values[spec.wireKey].value ? [] : [[spec.wireKey, value]]
      }),
    )
    return Object.keys(changes).length > 0 ? changes : null
  }
  const request = toRequest()

  return {
    loading: !enabled || !values || texts === null,
    loadError: error,
    dirty: request !== null,
    valid,
    reset: () => {
      if (values) setTexts(textsOf(fields, values))
    },
    save: async () => {
      if (request) await save(request)
    },
    values: values ?? null,
    texts,
    issues,
    setText: (name, text) =>
      setTexts((current) => (current ? { ...current, [name]: text } : current)),
  }
}

// Below the core settings key, so invalidating those reaches this one too.
export const moduleSettingsQuery = (
  moduleKey: string,
  wireKeys: readonly string[],
  orgId: string,
) =>
  queryOptions<SettingFieldValues>({
    queryKey: ['organizations', orgId, 'settings', moduleKey],
    queryFn: async () => {
      const { settingsApi } = await import('../api/backendApi')
      const fields: Record<string, ModuleSettingField> = await settingsApi.getModuleSettings({
        orgId,
        moduleKey,
      })
      return Object.fromEntries(wireKeys.map((key) => [key, numberSetting(fields, key)]))
    },
  })

export interface ModuleSettingsDeclaration {
  moduleKey: string
  fields: readonly SettingFieldSpec[]
}

export const defineModuleSettings = ({
  moduleKey,
  fields,
}: ModuleSettingsDeclaration): ModuleSettingsSection => {
  const wireKeys = fields.map((spec) => spec.wireKey)

  const useDraft = (organizationId: string, { enabled }: { enabled: boolean }) => {
    const queryClient = useQueryClient()
    const query = moduleSettingsQuery(moduleKey, wireKeys, organizationId)
    const update = useMutation({
      mutationFn: async (requestBody: Record<string, number>) => {
        const { settingsApi } = await import('../api/backendApi')
        return settingsApi.updateModuleSettings({ orgId: organizationId, moduleKey, requestBody })
      },
      // Also after a failure: another tab may have moved the values meanwhile.
      onSettled: () => {
        void queryClient.invalidateQueries({ queryKey: query.queryKey })
      },
    })
    return useSettingFieldsDraft({
      fields,
      organizationId,
      enabled,
      query,
      save: update.mutateAsync,
    })
  }

  const Section = lazy(() =>
    import('../components/settings/organization/SettingFields').then(
      ({ default: SettingFields }) => ({
        default: (props: ModuleSettingsSectionProps<SettingFieldsDraft>) =>
          createElement(SettingFields, { ...props, fields, module: moduleKey }),
      }),
    ),
  )

  return defineSettingsSection<SettingFieldsDraft>({ useDraft, Section })
}
