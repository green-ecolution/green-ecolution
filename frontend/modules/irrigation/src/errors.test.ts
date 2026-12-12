import { afterEach, describe, expect, it } from 'vitest'
import { ResponseError } from '@green-ecolution/backend-client'
import { resolveApiError } from '@green-ecolution/module-kit/lib/apiError'
import { errorCatalogKeys } from '@green-ecolution/module-kit/lib/i18n/errors'
import { getI18n, switchLanguage } from '@green-ecolution/module-kit/lib/i18n/instance'
import { translateIssueNow } from '@green-ecolution/module-kit/lib/i18n/validation'
import de from './locales/de'
import { irrigationManifest } from './manifest'

function flatten(value: unknown, prefix = ''): string[] {
  if (typeof value === 'string') return [prefix]
  if (value === null || typeof value !== 'object') return []
  return Object.entries(value).flatMap(([key, child]) =>
    flatten(child, prefix ? `${prefix}.${key}` : key),
  )
}

const respond = (status: number, body: unknown) =>
  new ResponseError(
    new Response(JSON.stringify(body), {
      status,
      headers: { 'content-type': 'application/json' },
    }),
  )

afterEach(async () => {
  await switchLanguage('de')
})

describe('irrigation error codes', () => {
  it('stay in the irrigation catalog, not in the core one', () => {
    const coreKeys = flatten(getI18n().getResourceBundle('de', 'errors'))
    const irrigationKeys = flatten(de.irrigation.errors)
    for (const key of [
      'code.irrigation.tree.in_cluster',
      'code.irrigation.cluster.trees_in_other_organization',
    ]) {
      expect(coreKeys).not.toContain(key)
      expect(irrigationKeys).toContain(key)
    }
  })

  it('are looked up in the irrigation namespaces first for an irrigation request', () => {
    const keys = errorCatalogKeys('code.plan.unknown_stop', 'irrigation')
    const own = irrigationManifest.i18n.namespaces.map(
      (namespace) => `${namespace}:errors.code.plan.unknown_stop`,
    )
    expect(keys.slice(0, own.length + 1)).toEqual([...own, 'errors:code.plan.unknown_stop'])
    expect(keys.slice(own.length + 1)).not.toEqual(expect.arrayContaining(own))
  })

  it.each([
    {
      lng: 'de',
      inCluster:
        'Der Baum gehört zu einer Bewässerungsgruppe und muss erst daraus entfernt werden.',
      mismatch:
        'Die ausgewählten Bäume gehören zu einer anderen Organisation als die Bewässerungsgruppe.',
    },
    {
      lng: 'en',
      inCluster: 'The tree belongs to a watering group and must be removed from it first.',
      mismatch: 'The selected trees belong to a different organization than the watering group.',
    },
  ] as const)(
    'word a code only irrigation raises in $lng',
    async ({ lng, inCluster, mismatch }) => {
      await switchLanguage(lng)

      const orgMismatch = await resolveApiError(
        respond(422, {
          error: 'the selected trees belong to a different organization than the cluster',
          code: 'irrigation.cluster.trees_in_other_organization',
        }),
      )
      expect(orgMismatch.messageKey).toBe('code.irrigation.cluster.trees_in_other_organization')
      expect(orgMismatch.message).toBe(mismatch)

      const treeInCluster = await resolveApiError(
        respond(409, { error: 'conflict', code: 'irrigation.tree.in_cluster' }),
      )
      expect(treeInCluster.messageKey).toBe('code.irrigation.tree.in_cluster')
      expect(treeInCluster.message).toBe(inCluster)
    },
  )

  it('word a core code for an irrigation plan', async () => {
    const info = await resolveApiError(respond(422, { error: 'x', code: 'plan.unknown_stop' }), {
      module: 'irrigation',
    })
    expect(info.message).toBe('Eine ausgewählte Bewässerungsgruppe existiert nicht mehr.')
  })
})

describe('irrigation validation texts in backend errors', () => {
  const violation = (validation: unknown) =>
    respond(400, { error: 'invalid', code: 'request.validation_failed', validation })

  it('render the broken rule of a cluster field', async () => {
    const name = await resolveApiError(
      violation({
        field: 'irrigation.cluster.name',
        key: 'irrigation.cluster.name.tooLong',
        params: { max: 255 },
      }),
    )
    expect(name.message).toBe('Name darf maximal 255 Zeichen lang sein.')
    expect(name.messageKey).toBe('validation:irrigation.cluster.name.tooLong')
  })

  it.each([
    { lng: 'de', text: 'Name ist erforderlich.' },
    { lng: 'en', text: 'Name is required.' },
  ] as const)('word an empty cluster name in $lng', async ({ lng, text }) => {
    await switchLanguage(lng)
    expect(
      translateIssueNow({ key: 'irrigation.cluster.name.empty', params: {} }, 'irrigation'),
    ).toBe(text)
  })
})
