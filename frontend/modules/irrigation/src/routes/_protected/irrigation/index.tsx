import { createFileRoute, redirect } from '@tanstack/react-router'

export const Route = createFileRoute('/_protected/irrigation/')({
  beforeLoad: () => {
    throw redirect({ to: '/irrigation/clusters', search: { page: 1 } })
  },
})
