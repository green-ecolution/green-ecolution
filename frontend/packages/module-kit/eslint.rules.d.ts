export function moduleImportRules(
  ownPackage: string,
  options?: { buildsOn?: string },
): { files: string[]; rules: Record<string, unknown> }

export const kitImportRules: { files: string[]; rules: Record<string, unknown> }
