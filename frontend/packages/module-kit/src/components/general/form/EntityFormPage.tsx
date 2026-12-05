import type { ReactNode } from 'react'
import type { LinkProps } from '@tanstack/react-router'
import { FormProvider, type FieldValues, type UseFormReturn } from 'react-hook-form'
import type { UseFormNavigationBlockerReturn } from '../../../hooks/form/useFormNavigationBlocker'
import FormPageHeader from '../FormPageHeader'
import UnsavedChangesDialog from './UnsavedChangesDialog'

interface EntityFormPageProps<TForm extends FieldValues> {
  backLink: { link: LinkProps; label: string }
  title: string
  description: string
  form: UseFormReturn<TForm>
  navigationBlocker: UseFormNavigationBlockerReturn
  children: ReactNode
}

const EntityFormPage = <TForm extends FieldValues>({
  backLink,
  title,
  description,
  form,
  navigationBlocker,
  children,
}: EntityFormPageProps<TForm>) => (
  <div className="container mt-6">
    <FormPageHeader backLink={backLink} title={title}>
      <p className="mb-5">{description}</p>
    </FormPageHeader>

    <section className="mt-10">
      <FormProvider {...form}>{children}</FormProvider>
    </section>

    <UnsavedChangesDialog blocker={navigationBlocker} />
  </div>
)

export default EntityFormPage
