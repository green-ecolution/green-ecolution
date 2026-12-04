import { describe, expect, it } from 'vitest'
import { ResponseError } from '@green-ecolution/backend-client'
import { resolveApiError } from '@green-ecolution/module-kit/lib/apiError'
import { errorCatalogKeys } from '@green-ecolution/module-kit/lib/i18n/errors'
import { getI18n } from '@green-ecolution/module-kit/lib/i18n/instance'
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

describe('irrigation error codes', () => {
  it('stay in the irrigation catalog, not in the core one', () => {
    const coreKeys = flatten(getI18n().getResourceBundle('de', 'errors'))
    const irrigationKeys = flatten(de.irrigation.errors)
    for (const key of [
      'code.conflict.tree_in_cluster',
      'code.organization_mismatch.trees_vs_cluster',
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

  it('word a code only irrigation raises', async () => {
    const mismatch = await resolveApiError(
      respond(422, {
        error: 'the selected trees belong to a different organization than the cluster',
        code: 'organization_mismatch.trees_vs_cluster',
      }),
    )
    expect(mismatch.messageKey).toBe('code.organization_mismatch.trees_vs_cluster')
    expect(mismatch.message).toBe(de.irrigation.errors.code.organization_mismatch.trees_vs_cluster)

    const inCluster = await resolveApiError(
      respond(409, { error: 'conflict', code: 'conflict.tree_in_cluster' }),
    )
    expect(inCluster.message).toBe(
      'Der Baum gehört zu einer Bewässerungsgruppe und muss erst daraus entfernt werden.',
    )
  })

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

  it('render the broken rule of a cluster or tree field', async () => {
    const name = await resolveApiError(
      violation({ field: 'cluster.name', key: 'cluster.name.tooLong', params: { max: 255 } }),
    )
    expect(name.message).toBe('Name darf maximal 255 Zeichen lang sein.')
    expect(name.messageKey).toBe('validation:cluster.name.tooLong')

    const species = await resolveApiError(
      violation({ field: 'species', key: 'tree.species.empty', params: {} }),
    )
    expect(species.messageKey).toBe('validation:tree.species.empty')
    expect(species.message).toBe('Art ist erforderlich.')
  })
})
