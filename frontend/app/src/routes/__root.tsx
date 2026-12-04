import App from '@/App'
import type { AuthSession } from '@green-ecolution/module-kit/lib/auth/session'
import { QueryClient } from '@tanstack/react-query'
import { ReactQueryDevtools } from '@tanstack/react-query-devtools'
import { createRootRouteWithContext } from '@tanstack/react-router'
import React from 'react'

const TanStackRouterDevtools = import.meta.env.PROD
  ? () => null
  : React.lazy(() =>
      import('@tanstack/react-router-devtools').then((res) => ({
        default: res.TanStackRouterDevtools,
      })),
    )

interface RouterContext {
  queryClient: QueryClient
  auth: AuthSession
}

export const Route = createRootRouteWithContext<RouterContext>()({
  component: Root,
})

function Root() {
  return (
    <>
      <ReactQueryDevtools initialIsOpen={false} position="bottom" />
      <TanStackRouterDevtools initialIsOpen={false} position="bottom-right" />
      <App />
    </>
  )
}
