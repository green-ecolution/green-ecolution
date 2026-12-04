import { useTranslation } from 'react-i18next'
import { Avatar, AvatarFallback, AvatarImage, Badge } from '@green-ecolution/ui'
import type { DrivingLicense, UserStatus } from '@green-ecolution/backend-client'
import type {
  OrganizationResponse,
  RoleResponse,
  UserResponse,
} from '@green-ecolution/module-kit/api/backendApi'
import { useUserStatusDetails } from '@green-ecolution/module-kit/hooks/details/useDetailsForUserStatus'
import { initialsOf } from '@/lib/initials'
import MemberActionButtons from './MemberActionButtons'
import { fullNameOf, phoneNumberIssue, sinceLabel } from './memberList'
import MemberOrganizationCard from './MemberOrganizationCard'
import MemberProfileCard from './MemberProfileCard'
import MemberRolesCard from './MemberRolesCard'
import type { MemberProfileDraft } from './useMemberProfileDraft'

interface MemberDetailProps {
  user: UserResponse
  draft: MemberProfileDraft
  dirty: boolean
  isSelf: boolean
  canUpdate: boolean
  canReadRoles: boolean
  canReadOrganizations: boolean
  organizations: OrganizationResponse[]
  assignableRoles: RoleResponse[]
  roleError: string | null
  organizationError: string | null
  saving: boolean
  onStatusChange: (status: UserStatus) => void
  onDrivingLicensesChange: (licenses: DrivingLicense[]) => void
  onPhoneNumberChange: (value: string) => void
  onEmployeeIdChange: (value: string) => void
  onPlanSelectableChange: (value: boolean) => void
  onRoleAssign: (roleId: string) => void
  onRoleRevoke: (roleId: string) => void
  onOrganizationChange: (orgId: string) => void
  onSave: () => void
  onCancel: () => void
  renderActionBar: boolean
}

const MemberDetail = ({
  user,
  draft,
  dirty,
  isSelf,
  canUpdate,
  canReadRoles,
  canReadOrganizations,
  organizations,
  assignableRoles,
  roleError,
  organizationError,
  saving,
  onStatusChange,
  onDrivingLicensesChange,
  onPhoneNumberChange,
  onEmployeeIdChange,
  onPlanSelectableChange,
  onRoleAssign,
  onRoleRevoke,
  onOrganizationChange,
  onSave,
  onCancel,
  renderActionBar,
}: MemberDetailProps) => {
  const { t } = useTranslation('settings')
  const getUserStatusDetails = useUserStatusDetails()
  const status = getUserStatusDetails(user.status)
  const since = sinceLabel(user.createdAt)
  const organization = user.organization ?? undefined

  const phoneNumberInvalid = phoneNumberIssue(draft.phoneNumber) !== null
  const organizationLockedReason = isSelf ? t('members.selfOrganizationLocked') : null
  const rolesLockedReason = isSelf
    ? t('members.selfRolesLocked')
    : organization === undefined
      ? t('members.noOrganizationRolesLocked')
      : null

  return (
    <div className="flex flex-col gap-6">
      <header className="flex min-w-0 items-start gap-4">
        <Avatar size="lg" className="rounded-xl">
          {user.avatarUrl && <AvatarImage src={user.avatarUrl} alt="" />}
          <AvatarFallback variant="user" className="rounded-xl">
            {initialsOf(user.firstName, user.lastName)}
          </AvatarFallback>
        </Avatar>
        <div className="min-w-0 flex-1">
          <h2 className="font-lato text-2xl font-bold text-dark break-words">{fullNameOf(user)}</h2>
          <p className="mt-0.5 flex flex-wrap items-center gap-x-1.5 gap-y-1 text-sm text-dark-600">
            <span className="truncate">
              {user.username} · {user.email}
              {since ? ` · ${t('members.sinceLabel', { since })}` : ''}
            </span>
            {!user.emailVerified && (
              <Badge variant="outline-yellow">{t('members.emailNotVerified')}</Badge>
            )}
          </p>
        </div>
        <Badge variant={status.color}>{status.label}</Badge>
      </header>

      <div className="@container">
        <div className="grid gap-4 @min-[48rem]:grid-cols-2">
          <MemberOrganizationCard
            organization={organization}
            organizations={organizations}
            editable={canUpdate && canReadOrganizations && !isSelf}
            lockedReason={organizationLockedReason}
            error={organizationError}
            onChange={onOrganizationChange}
          />

          <MemberRolesCard
            roles={user.roles}
            assignable={assignableRoles}
            editable={canUpdate && canReadRoles && !isSelf && organization !== undefined}
            lockedReason={rolesLockedReason}
            error={roleError}
            onAssign={onRoleAssign}
            onRevoke={onRoleRevoke}
          />

          <MemberProfileCard
            draft={draft}
            editable={canUpdate}
            onStatusChange={onStatusChange}
            onDrivingLicensesChange={onDrivingLicensesChange}
            onPhoneNumberChange={onPhoneNumberChange}
            onEmployeeIdChange={onEmployeeIdChange}
            onPlanSelectableChange={onPlanSelectableChange}
          />
        </div>
      </div>

      {renderActionBar && dirty && canUpdate && (
        <div className="sticky bottom-0 -mt-6 flex flex-col-reverse gap-2 border-t border-dark-200 bg-[var(--member-panel-bg,var(--color-dark-50))] pb-3 pt-6 sm:flex-row sm:items-center sm:justify-end sm:gap-3">
          <MemberActionButtons
            saving={saving}
            phoneNumberInvalid={phoneNumberInvalid}
            onSave={onSave}
            onCancel={onCancel}
          />
        </div>
      )}
    </div>
  )
}

export default MemberDetail
