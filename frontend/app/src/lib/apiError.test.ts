import { beforeAll, describe, it, expect, vi } from 'vitest'
import { FetchError, ResponseError } from '@green-ecolution/backend-client'
import { getI18n } from '@green-ecolution/module-kit/lib/i18n/instance'
import { resolveApiError } from '@green-ecolution/module-kit/lib/apiError'
import errors from '@/locales/de/errors.json'

const alphaDe = {
  errors: {
    code: {
      conflict: { thing_in_group: 'Das Ding gehört zu einer Gruppe.' },
      plan: { unknown_stop: 'Ein ausgewähltes Ding existiert nicht mehr.' },
    },
  },
  validation: { thing: { name: { tooLong: 'Name darf maximal {max} Zeichen lang sein.' } } },
}

vi.mock('@green-ecolution/module-kit/modules/registry', async () => ({
  moduleManifests: [
    (await import('@green-ecolution/module-kit/testing/probeManifest')).probeModule('alpha', {
      i18n: { namespaces: ['alpha'], load: () => Promise.resolve({}) },
    }),
  ],
}))

// The test setup created the i18n instance before this file's registry mock applied.
beforeAll(() => {
  getI18n().addResourceBundle('de', 'alpha', alphaDe)
})

const respond = (status: number, body?: unknown, contentType = 'application/json') =>
  new ResponseError(
    new Response(body === undefined ? null : JSON.stringify(body), {
      status,
      headers: { 'content-type': contentType },
    }),
  )

describe('resolveApiError', () => {
  it('prefers the named cause over the status text', async () => {
    const info = await resolveApiError(
      respond(422, {
        error: 'the role belongs to a different organization than the user',
        code: 'organization_mismatch.role_vs_user',
      }),
    )

    expect(info.status).toBe(422)
    expect(info.code).toBe('organization_mismatch.role_vs_user')
    expect(info.messageKey).toBe('code.organization_mismatch.role_vs_user')
    expect(info.message).toBe(errors.code.organization_mismatch.role_vs_user)
  })

  it('finds a code only a module raises in that module catalog', async () => {
    const info = await resolveApiError(
      respond(422, {
        error: 'the thing belongs to a group',
        code: 'conflict.thing_in_group',
      }),
    )

    expect(info.messageKey).toBe('code.conflict.thing_in_group')
    expect(info.message).toBe(alphaDe.errors.code.conflict.thing_in_group)
  })

  it('words a core code neutrally without the module of the request', async () => {
    const info = await resolveApiError(respond(422, { error: 'x', code: 'plan.unknown_stop' }))

    expect(info.message).toBe(errors.code.plan.unknown_stop)
  })

  it('takes the wording of the module the request belonged to', async () => {
    const info = await resolveApiError(respond(422, { error: 'x', code: 'plan.unknown_stop' }), {
      module: 'alpha',
    })

    expect(info.message).toBe(alphaDe.errors.code.plan.unknown_stop)
  })

  it('falls back to the status text for an unknown code', async () => {
    const info = await resolveApiError(
      respond(422, { error: 'something new', code: 'not_in_catalog' }),
    )

    expect(info.messageKey).toBe('status.422')
    expect(info.message).toBe(errors.status['422'])
    expect(info.code).toBe('not_in_catalog')
  })

  it('keeps the status text when the body names no cause', async () => {
    const info = await resolveApiError(respond(409, { error: 'resource already exists' }))

    expect(info.messageKey).toBe('status.409')
    expect(info.detail).toBe('resource already exists')
  })

  it('uses the backend prose when the status is unmapped', async () => {
    const info = await resolveApiError(respond(418, { error: 'I am a teapot' }))

    expect(info.message).toBe('I am a teapot')
    expect(info.messageKey).toBe('detail')
  })

  it('reports the status when neither catalog nor body help', async () => {
    const info = await resolveApiError(respond(418))

    expect(info.message).toContain('418')
    expect(info.messageKey).toBe('status.unknown')
  })

  it('survives a non-JSON body from a proxy', async () => {
    const error = new ResponseError(
      new Response('<html>502 Bad Gateway</html>', {
        status: 502,
        headers: { 'content-type': 'text/html' },
      }),
    )
    const info = await resolveApiError(error)

    expect(info.messageKey).toBe('status.502')
    expect(info.detail).toContain('Bad Gateway')
  })

  it('reports an unreachable server', async () => {
    const info = await resolveApiError(new FetchError(new Error('network down')))

    expect(info.messageKey).toBe('offline')
  })
})

describe('field validation reported by the backend', () => {
  const violation = (validation: unknown) =>
    respond(400, {
      error: 'thing.name length 300 exceeds max 255',
      code: 'request.validation_failed',
      validation,
    })

  it('renders the broken rule instead of the generic 400 text', async () => {
    const info = await resolveApiError(
      violation({ field: 'thing.name', key: 'thing.name.tooLong', params: { max: 255 } }),
    )

    expect(info.message).toBe('Name darf maximal 255 Zeichen lang sein.')
    expect(info.messageKey).toBe('validation:thing.name.tooLong')
  })

  it('exposes the issue so a form can attach it to the field', async () => {
    const info = await resolveApiError(
      violation({ field: 'thing.species', key: 'thing.species.empty', params: {} }),
    )

    expect(info.validation).toEqual({
      field: 'thing.species',
      key: 'thing.species.empty',
      params: {},
    })
  })

  it('falls back to the status text when the key has no catalog entry', async () => {
    const info = await resolveApiError(
      violation({ field: 'sensor.id', key: 'sensor.id.tooLong', params: { max: 64 } }),
    )

    expect(info.messageKey).toBe('status.400')
  })

  it('ignores a malformed validation block rather than throwing', async () => {
    const info = await resolveApiError(violation({ key: 'thing.name.tooLong' }))

    expect(info.validation).toBeUndefined()
    expect(info.messageKey).toBe('status.400')
  })
})
