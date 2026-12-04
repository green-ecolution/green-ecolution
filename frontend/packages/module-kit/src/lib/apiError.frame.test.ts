import { ResponseError } from '@green-ecolution/backend-client'
import { beforeEach, expect, it } from 'vitest'
import { getI18n, switchLanguage } from './i18n/instance'
import { resolveApiError } from './apiError'

beforeEach(async () => {
  localStorage.clear()
  await switchLanguage('de')
})

function errorWith(status: number, body: unknown): ResponseError {
  const response = new Response(JSON.stringify(body), {
    status,
    headers: { 'content-type': 'application/json' },
  })
  return new ResponseError(response, 'Response returned an error code')
}

it('prefers the named code over the status', async () => {
  const info = await resolveApiError(
    errorWith(422, { error: 'mismatch', code: 'organization_mismatch.role_vs_user' }),
  )
  expect(info.message).toBe(
    'Die Rolle gehört zu einer anderen Organisation als die ausgewählte Person.',
  )
  expect(info.messageKey).toBe('code.organization_mismatch.role_vs_user')
})

it('points messageKey at the validation catalog for field errors', async () => {
  const info = await resolveApiError(
    errorWith(422, {
      error: 'validation failed',
      code: 'request.validation_failed',
      validation: {
        path: 'number_plate',
        field: 'number_plate',
        key: 'vehicle.number_plate.empty',
        params: {},
      },
    }),
  )
  expect(info.messageKey).toBe('validation:vehicle.number_plate.empty')
  expect(info.message).toBe('Kennzeichen ist erforderlich.')
})

it('renders a frame sentence with the resolved reason', async () => {
  const info = await resolveApiError(errorWith(403, { error: 'forbidden' }))
  expect(getI18n().t('errors:frame.planStartFailed', { reason: info.message })).toBe(
    'Der Einsatzplan konnte nicht gestartet werden: Für diese Aktion fehlt dir die Berechtigung.',
  )
})
