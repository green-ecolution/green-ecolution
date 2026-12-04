import { useEffect, useMemo, useState, type CSSProperties } from 'react'
import { useQuery } from '@tanstack/react-query'
import { useBlocker } from '@tanstack/react-router'
import { useTranslation } from 'react-i18next'
import { Plus } from 'lucide-react'
import type { TFunction } from 'i18next'
import {
  AlertDialog,
  AlertDialogAction,
  AlertDialogCancel,
  AlertDialogContent,
  AlertDialogDescription,
  AlertDialogFooter,
  AlertDialogHeader,
  AlertDialogTitle,
  Button,
  Drawer,
  DrawerContent,
  DrawerFooter,
} from '@green-ecolution/ui'
import type { UserResponse } from '@green-ecolution/module-kit/api/backendApi'
import { roleQueries, userQueries } from '@green-ecolution/module-kit/api/queries'
import { buildOrganizationRows } from '@/lib/auth/scope/organizationRows'
import { useUserMutations } from '@/hooks/useUserMutations'
import { useContainerWiderThan } from '@/hooks/useContainerWiderThan'
import { TWO_PANE_MIN_WIDTH } from '../twoPaneWidth'
import { statusOf } from '@/lib/httpError'
import { readAuthBypass } from '@green-ecolution/module-kit/lib/auth/runtimeConfig'
import AddMemberDialog from './AddMemberDialog'
import MemberActionButtons from './MemberActionButtons'
import MemberDetail from './MemberDetail'
import MemberList from './MemberList'
import MembersEmptyState from './MembersEmptyState'
import {
  buildTree,
  flatten,
} from '@green-ecolution/module-kit/components/settings/organization/organizationTree'
import { useSettingsOrganization } from '../organization/useSettingsOrganization'
import { fullNameOf, isFiltered, phoneNumberIssue } from './memberList'
import { useMemberProfileDraft } from './useMemberProfileDraft'

const PER_PAGE = 50
const SEARCH_DEBOUNCE_MS = 300

const roleErrorMessage = (error: unknown, t: TFunction<'settings'>): string | null => {
  switch (statusOf(error)) {
    case 403:
      return t('members.roleErrorTooPowerful')
    case 409:
      return t('members.roleErrorSelfAccount')
    default:
      return null
  }
}

const organizationErrorMessage = (error: unknown, t: TFunction<'settings'>): string | null => {
  switch (statusOf(error)) {
    case 403:
      return t('members.organizationErrorForbidden')
    case 409:
      return t('members.organizationErrorSelfAccount')
    default:
      return null
  }
}

const trimmedOrNull = (value: string): string | null => {
  const trimmed = value.trim()
  return trimmed.length === 0 ? null : trimmed
}

const MembersPage = () => {
  const { t } = useTranslation(['settings', 'common'])
  const { orgId, organizations: visibleOrganizations, can } = useSettingsOrganization()
  const canUpdate = can(['user:update'])
  const canReadRoles = can(['role:read'])
  const canReadOrganizations = can(['organization:read'])
  const canCreate = can(['user:create']) && !readAuthBypass()
  const { ref: layoutRef, isWide } = useContainerWiderThan<HTMLDivElement>(TWO_PANE_MIN_WIDTH)

  const [search, setSearch] = useState('')
  const [debouncedSearch, setDebouncedSearch] = useState('')
  const [includeDescendants, setIncludeDescendants] = useState(true)
  const [roleFilter, setRoleFilter] = useState<string | null>(null)
  const [page, setPage] = useState(1)
  const [selectedId, setSelectedId] = useState<string | null>(null)
  const [loadedUser, setLoadedUser] = useState<UserResponse | null>(null)
  const [detailOpen, setDetailOpen] = useState(false)
  const [pendingSelection, setPendingSelection] = useState<string | null>(null)
  const [pendingClose, setPendingClose] = useState(false)
  const [confirmOrgChange, setConfirmOrgChange] = useState<string | null>(null)
  const [addOpen, setAddOpen] = useState(false)
  const [addBusy, setAddBusy] = useState(false)

  useEffect(() => {
    const timeout = setTimeout(() => setDebouncedSearch(search.trim()), SEARCH_DEBOUNCE_MS)
    return () => clearTimeout(timeout)
  }, [search])

  const { data: me } = useQuery(userQueries.me())

  const {
    data: userPage,
    isLoading: usersLoading,
    isFetching: usersFetching,
  } = useQuery(
    userQueries.list({
      page,
      perPage: PER_PAGE,
      query: debouncedSearch || undefined,
      organizationId: orgId,
      includeDescendants,
      roleId: roleFilter ?? undefined,
    }),
  )

  const members = useMemo(() => userPage?.data ?? [], [userPage])
  const selected = members.find((user) => user.id === selectedId) ?? null
  const selectedOrgId = selected?.organization?.id ?? null

  // Assignable roles come from the selected person's own organization, never
  // from the caller's wider visible subtree: a role grants its permissions
  // for the owning organization and its whole subtree, so offering a parent
  // organization's role here would let the caller hand out rights over that
  // parent's entire subtree (the backend rejects the mismatch with 409 as a
  // second line of defense). Do not swap this for `roleQueries.visible()` —
  // that query is for the list filter below only.
  const { data: assignableOrgRoles } = useQuery({
    ...roleQueries.org(selectedOrgId ?? ''),
    enabled: canReadRoles && selectedOrgId !== null,
  })

  // The list filter covers every organization the caller can see, unlike the
  // assignment picker above.
  const { data: filterVisibleRoles } = useQuery({
    ...roleQueries.visible(),
    enabled: canReadRoles,
  })

  const { data: ownOrgRoles } = useQuery({
    ...roleQueries.org(orgId),
    enabled: canReadRoles,
  })

  const { assignRole, revokeRole, setOrganization, updateProfile } = useUserMutations()
  const draftState = useMemberProfileDraft()
  const { draft, dirty, edit, discard } = draftState

  // Leaving while a person is being added loses the one-time password as well.
  const blocker = useBlocker({
    shouldBlockFn: () => dirty || addBusy,
    // Also gates the browser's own unload prompt; see useFormNavigationBlocker.
    enableBeforeUnload: () => dirty || addBusy,
    withResolver: true,
  })

  const total = userPage?.pagination.totalRecords ?? 0
  const totalPages = userPage?.pagination.totalPages ?? 1

  const assignableRoles = (assignableOrgRoles ?? []).filter(
    (role) => !role.isTemplate && !(selected?.roles ?? []).some((held) => held.id === role.id),
  )
  const orgRoot = buildTree(visibleOrganizations, orgId)
  const subtree = orgRoot ? flatten(orgRoot) : []
  const hasSubOrganizations = subtree.length > 1
  // A role belongs to exactly one organization and its holder must be a member of
  // it, so only roles of the listed organizations can ever match the list.
  const listedOrgIds = new Set(includeDescendants ? subtree.map((org) => org.id) : [orgId])
  const filterRoles = (filterVisibleRoles ?? []).filter(
    (role) =>
      !role.isTemplate && role.organizationId != null && listedOrgIds.has(role.organizationId),
  )
  const filtered = isFiltered(search, roleFilter)
  // Tree order instead of the API's alphabetical order.
  const organizationList = buildOrganizationRows(visibleOrganizations).flatMap(
    (row) => visibleOrganizations.find((org) => org.id === row.id) ?? [],
  )
  const ownOrganizationName = visibleOrganizations.find((org) => org.id === orgId)?.name ?? ''
  const nobodyElseListed =
    !usersLoading &&
    userPage !== undefined &&
    includeDescendants &&
    page === 1 &&
    !filtered &&
    !isFiltered(debouncedSearch, roleFilter) &&
    members.every((user) => user.id === me?.id)
  const ownListing = members.find((user) => user.id === me?.id)
  const isSelf = selected !== null && selected.id === me?.id

  useEffect(() => {
    // Only in the two-pane layout, where the detail pane is always visible. In
    // the Drawer layout, auto-selecting would pop it open on page load.
    if (!isWide || selectedId !== null || members.length === 0) return
    // eslint-disable-next-line react-hooks/set-state-in-effect, react-x/set-state-in-effect -- picks a default once query data loads, so the detail pane isn't empty
    setSelectedId(members[0].id)
  }, [isWide, selectedId, members])

  useEffect(() => {
    // Keyed on the object, not the id: after a save the invalidated query hands
    // back a new object and the draft must pick up the server's truth. Structural
    // sharing keeps the reference stable when nothing changed, so an in-progress
    // edit survives a refetch that returns the same data.
    if (selected === loadedUser) return
    // eslint-disable-next-line react-hooks/set-state-in-effect, react-x/set-state-in-effect -- loads the freshly fetched member into the draft
    setLoadedUser(selected)
    if (selected) edit(selected)
    // A person nobody can see must not keep a dirty draft around: it would arm
    // the unsaved-changes blocker for a form that cannot be reached or saved.
    else discard()
  }, [selected, loadedUser, edit, discard])

  useEffect(() => {
    // A selection that vanished from an unfiltered list is gone for good (paged
    // away or deleted), so drop it and let the auto-selection take over. With a
    // filter active the selection is only hidden, and the pane offers a reset.
    // Settled data only: a just-added person is missing from the cached page until the refetch lands.
    if (selectedId === null || selected !== null || usersLoading || usersFetching || filtered)
      return
    // eslint-disable-next-line react-hooks/set-state-in-effect, react-x/set-state-in-effect -- drops a selection the refreshed list no longer contains
    setSelectedId(null)
  }, [selectedId, selected, usersLoading, usersFetching, filtered])

  const goTo = (userId: string) => {
    setSelectedId(userId)
    setDetailOpen(true)
    assignRole.reset()
    revokeRole.reset()
    setOrganization.reset()
    updateProfile.reset()
  }

  const select = (user: UserResponse) => {
    if (user.id === selectedId) {
      setDetailOpen(true)
      return
    }
    if (dirty) {
      setPendingSelection(user.id)
      return
    }
    goTo(user.id)
  }

  const resetDraft = () => {
    if (selected) edit(selected)
  }

  const requestClose = (open: boolean) => {
    if (open) return
    if (dirty) {
      setPendingClose(true)
      return
    }
    setDetailOpen(false)
  }

  const confirmDiscard = () => {
    if (pendingClose) {
      setPendingClose(false)
      setDetailOpen(false)
      resetDraft()
      return
    }
    const next = pendingSelection
    setPendingSelection(null)
    if (next !== null) goTo(next)
  }

  const changeSearch = (value: string) => {
    setSearch(value)
    setPage(1)
  }

  const changeIncludeDescendants = (value: boolean) => {
    setIncludeDescendants(value)
    setRoleFilter(null)
    setPage(1)
  }

  const changeRoleFilter = (roleId: string | null) => {
    setRoleFilter(roleId)
    setPage(1)
  }

  const selectCreated = (user: UserResponse) => {
    setSearch('')
    setDebouncedSearch('')
    setRoleFilter(null)
    setPage(1)
    if (dirty) setPendingSelection(user.id)
    else goTo(user.id)
  }

  const resetFilters = () => {
    setSearch('')
    setDebouncedSearch('')
    setRoleFilter(null)
    setPage(1)
  }

  const assign = (roleId: string) => {
    if (!selected) return
    assignRole.mutate(
      { userId: selected.id, roleId },
      // Clears a stale failure of the sibling mutation, which shares the card's
      // single error slot.
      { onSuccess: () => revokeRole.reset() },
    )
  }

  const revoke = (roleId: string) => {
    if (!selected) return
    revokeRole.mutate({ userId: selected.id, roleId }, { onSuccess: () => assignRole.reset() })
  }

  const moveToOrganization = () => {
    if (!selected || confirmOrgChange === null) return
    setOrganization.mutate({ userId: selected.id, organizationId: confirmOrgChange })
  }

  const save = () => {
    if (!draft) return
    updateProfile.mutate(
      {
        userId: draft.userId,
        employeeId: trimmedOrNull(draft.employeeId),
        phoneNumber: trimmedOrNull(draft.phoneNumber),
        // Replace-style endpoint: the draft round-trips the avatar so saving a
        // profile cannot wipe it.
        avatarUrl: draft.avatarUrl,
        status: draft.status,
        drivingLicenses: draft.drivingLicenses,
        planSelectable: draft.planSelectable,
      },
      {
        onSuccess: (updated) => {
          setLoadedUser(updated)
          edit(updated)
        },
      },
    )
  }

  const list = (
    <MemberList
      members={members}
      total={total}
      page={page}
      totalPages={totalPages}
      loading={usersLoading}
      selectedId={selectedId}
      search={search}
      headline={t(
        // Follows the query rather than the input, so it never counts the previous result.
        isFiltered(debouncedSearch, roleFilter)
          ? 'members.headlineFiltered'
          : includeDescendants && hasSubOrganizations
            ? 'members.headlineWithChildren'
            : 'members.headline',
        {
          count: total,
          name: visibleOrganizations.find((org) => org.id === orgId)?.name ?? '',
        },
      )}
      includeDescendants={includeDescendants}
      showDescendantsToggle={hasSubOrganizations}
      roleFilter={roleFilter}
      organizations={organizationList}
      roles={filterRoles}
      onSearchChange={changeSearch}
      onIncludeDescendantsChange={changeIncludeDescendants}
      onRoleFilterChange={changeRoleFilter}
      onPageChange={setPage}
      onSelect={select}
    />
  )

  const renderDetail = (renderActionBar: boolean) => {
    if (selectedId !== null && selected === null) {
      if (!filtered) return null
      return (
        <div className="flex flex-col items-start gap-3">
          <p className="text-sm text-dark-600">{t('members.notMatchingFilter')}</p>
          <Button type="button" variant="outline" onClick={resetFilters}>
            {t('members.resetFilters')}
          </Button>
        </div>
      )
    }

    return (
      selected &&
      draft && (
        <MemberDetail
          user={selected}
          draft={draft}
          dirty={dirty}
          isSelf={isSelf}
          canUpdate={canUpdate}
          canReadRoles={canReadRoles}
          canReadOrganizations={canReadOrganizations}
          organizations={organizationList}
          assignableRoles={assignableRoles}
          roleError={roleErrorMessage(assignRole.error ?? revokeRole.error, t)}
          organizationError={organizationErrorMessage(setOrganization.error, t)}
          saving={updateProfile.isPending}
          onStatusChange={draftState.setStatus}
          onDrivingLicensesChange={draftState.setDrivingLicenses}
          onPhoneNumberChange={draftState.setPhoneNumber}
          onEmployeeIdChange={draftState.setEmployeeId}
          onPlanSelectableChange={draftState.setPlanSelectable}
          onRoleAssign={assign}
          onRoleRevoke={revoke}
          onOrganizationChange={setConfirmOrgChange}
          onSave={save}
          onCancel={resetDraft}
          renderActionBar={renderActionBar}
        />
      )
    )
  }

  const targetOrganization = organizationList.find((org) => org.id === confirmOrgChange) ?? null
  const sourceOrganizationName = selected?.organization?.name ?? null

  const detailDrawer = (
    <Drawer open={detailOpen} onOpenChange={requestClose}>
      <DrawerContent className="max-h-[90vh]">
        {/* Content scrolls in its own region; the actions live in a fixed
        footer below so they stay anchored to the drawer bottom. */}
        <div className="min-h-0 flex-1 overflow-y-auto p-4">{renderDetail(false)}</div>
        {draft && dirty && canUpdate && (
          <DrawerFooter className="flex-col-reverse gap-2 border-t border-dark-200 sm:flex-row sm:items-center sm:justify-end sm:gap-3">
            <MemberActionButtons
              saving={updateProfile.isPending}
              phoneNumberInvalid={phoneNumberIssue(draft.phoneNumber) !== null}
              onSave={save}
              onCancel={resetDraft}
            />
          </DrawerFooter>
        )}
      </DrawerContent>
    </Drawer>
  )

  const addButton = (
    <Button type="button" size="sm" onClick={() => setAddOpen(true)}>
      <Plus className="size-4" aria-hidden />
      {t('members.add.button')}
    </Button>
  )

  return (
    <>
      {nobodyElseListed ? (
        <div className="flex flex-col gap-6">
          <h2 className="font-lato text-2xl font-bold text-dark">{t('nav.members')}</h2>
          <MembersEmptyState
            organizationName={ownOrganizationName}
            variant={ownListing ? 'onlyMe' : 'none'}
            viewerName={me ? fullNameOf(me) : null}
            onAdd={canCreate ? () => setAddOpen(true) : undefined}
            onEditOwnProfile={ownListing ? () => select(ownListing) : undefined}
          />
          {/* The own profile opens in the Drawer at every width: there is no list beside it. */}
          {detailDrawer}
        </div>
      ) : (
        <>
          {canCreate && <div className="mb-4 flex justify-end">{addButton}</div>}
          {/* Measured, not the branch content, so the ResizeObserver keeps observing
          across the two-pane <-> Drawer switch instead of losing its element. */}
          <div ref={layoutRef}>
            {isWide ? (
              <div className="grid grid-cols-[300px_minmax(0,1fr)] gap-6">
                {list}
                {/* --member-panel-bg lets the sticky action bar blend into its surface. */}
                <div
                  className="min-w-0"
                  style={{ '--member-panel-bg': 'var(--color-dark-50)' } as CSSProperties}
                >
                  {renderDetail(true)}
                </div>
              </div>
            ) : (
              <>
                {list}
                {detailDrawer}
              </>
            )}
          </div>
        </>
      )}

      <AddMemberDialog
        open={addOpen}
        organizationId={orgId}
        organizationName={ownOrganizationName}
        roles={canReadRoles ? (ownOrgRoles ?? []) : null}
        onOpenChange={setAddOpen}
        onCreated={selectCreated}
        onBusyChange={setAddBusy}
      />

      <AlertDialog
        open={confirmOrgChange !== null}
        onOpenChange={(open) => {
          if (!open) setConfirmOrgChange(null)
        }}
      >
        <AlertDialogContent>
          <AlertDialogHeader>
            <AlertDialogTitle>{t('members.moveDialog.title')}</AlertDialogTitle>
            <AlertDialogDescription>
              {selected && targetOrganization
                ? t(
                    sourceOrganizationName
                      ? 'members.moveDialog.descriptionWithSource'
                      : 'members.moveDialog.descriptionWithoutSource',
                    {
                      name: fullNameOf(selected),
                      from: sourceOrganizationName ?? '',
                      to: targetOrganization.name,
                    },
                  )
                : null}
            </AlertDialogDescription>
          </AlertDialogHeader>
          <AlertDialogFooter>
            <AlertDialogCancel>{t('common:actions.cancel')}</AlertDialogCancel>
            <AlertDialogAction onClick={moveToOrganization}>
              {t('members.moveDialog.confirm')}
            </AlertDialogAction>
          </AlertDialogFooter>
        </AlertDialogContent>
      </AlertDialog>

      <AlertDialog
        open={pendingSelection !== null || pendingClose}
        onOpenChange={(open) => {
          if (open) return
          setPendingSelection(null)
          setPendingClose(false)
        }}
      >
        <AlertDialogContent>
          <AlertDialogHeader>
            <AlertDialogTitle>{t('dialog.discardChanges.title')}</AlertDialogTitle>
            <AlertDialogDescription>{t('members.discardDescription')}</AlertDialogDescription>
          </AlertDialogHeader>
          <AlertDialogFooter>
            <AlertDialogCancel>{t('dialog.discardChanges.continueEditing')}</AlertDialogCancel>
            <AlertDialogAction onClick={confirmDiscard}>
              {t('dialog.discardChanges.discard')}
            </AlertDialogAction>
          </AlertDialogFooter>
        </AlertDialogContent>
      </AlertDialog>

      {blocker.status === 'blocked' && (
        <AlertDialog open onOpenChange={() => blocker.reset?.()}>
          <AlertDialogContent>
            <AlertDialogHeader>
              <AlertDialogTitle>{t('common:dialog.unsavedChanges.title')}</AlertDialogTitle>
              <AlertDialogDescription>
                {t(addBusy ? 'members.add.leaveDescription' : 'members.leaveDescription')}
              </AlertDialogDescription>
            </AlertDialogHeader>
            <AlertDialogFooter>
              <AlertDialogCancel onClick={() => blocker.reset?.()}>
                {t('dialog.discardChanges.continueEditing')}
              </AlertDialogCancel>
              <AlertDialogAction onClick={() => blocker.proceed?.()}>
                {t('common:dialog.unsavedChanges.confirm')}
              </AlertDialogAction>
            </AlertDialogFooter>
          </AlertDialogContent>
        </AlertDialog>
      )}
    </>
  )
}

export default MembersPage
