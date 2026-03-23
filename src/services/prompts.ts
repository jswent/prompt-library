import { useQuery, useMutation, useQueryClient } from '@tanstack/react-query'
import { toast } from 'sonner'
import { logger } from '@/lib/logger'
import {
  commands,
  type Prompt,
  type CreatePrompt,
  type UpdatePrompt,
} from '@/lib/tauri-bindings'
import { foldersQueryKeys } from './folders'

export const promptsQueryKeys = {
  all: ['prompts'] as const,
  list: (filters?: string[], folderId?: number | null, showDeleted?: boolean) =>
    [...promptsQueryKeys.all, 'list', filters, folderId, showDeleted] as const,
  detail: (id: number) => [...promptsQueryKeys.all, 'detail', id] as const,
  labels: () => [...promptsQueryKeys.all, 'labels'] as const,
}

export function usePrompts(
  labelFilter?: string[],
  folderId?: number | null,
  showDeleted?: boolean
) {
  return useQuery({
    queryKey: promptsQueryKeys.list(labelFilter, folderId, showDeleted),
    queryFn: async (): Promise<Prompt[]> => {
      logger.debug('Loading prompts', { labelFilter, folderId, showDeleted })
      const result = await commands.listPrompts(
        labelFilter ?? null,
        folderId ?? null,
        showDeleted ?? null
      )
      if (result.status === 'error') {
        logger.error('Failed to load prompts', { error: result.error })
        throw new Error(result.error)
      }
      return result.data
    },
  })
}

export function usePrompt(id: number | null) {
  return useQuery({
    queryKey: promptsQueryKeys.detail(id ?? 0),
    queryFn: async (): Promise<Prompt> => {
      if (id === null) throw new Error('No prompt ID')
      const result = await commands.getPrompt(id)
      if (result.status === 'error') throw new Error(result.error)
      return result.data
    },
    enabled: id !== null,
  })
}

export function useLabels() {
  return useQuery({
    queryKey: promptsQueryKeys.labels(),
    queryFn: async (): Promise<string[]> => {
      const result = await commands.listLabels()
      if (result.status === 'error') throw new Error(result.error)
      return result.data
    },
  })
}

export function useCreatePrompt() {
  const queryClient = useQueryClient()
  return useMutation({
    mutationFn: async (input: CreatePrompt) => {
      const result = await commands.createPrompt(input)
      if (result.status === 'error') {
        logger.error('Failed to create prompt', { error: result.error })
        toast.error('Failed to create prompt', { description: result.error })
        throw new Error(result.error)
      }
      return result.data
    },
    onSuccess: () => {
      queryClient.invalidateQueries({ queryKey: promptsQueryKeys.all })
      queryClient.invalidateQueries({ queryKey: foldersQueryKeys.all })
      toast.success('Prompt created')
    },
  })
}

export function useUpdatePrompt() {
  const queryClient = useQueryClient()
  return useMutation({
    mutationFn: async (input: UpdatePrompt) => {
      const result = await commands.updatePrompt(input)
      if (result.status === 'error') {
        logger.error('Failed to update prompt', { error: result.error })
        toast.error('Failed to update prompt', { description: result.error })
        throw new Error(result.error)
      }
      return result.data
    },
    onSuccess: () => {
      queryClient.invalidateQueries({ queryKey: promptsQueryKeys.all })
      toast.success('Prompt updated')
    },
  })
}

export function useDeletePrompt() {
  const queryClient = useQueryClient()
  return useMutation({
    mutationFn: async (id: number) => {
      const result = await commands.deletePrompt(id)
      if (result.status === 'error') {
        toast.error('Failed to delete prompt', { description: result.error })
        throw new Error(result.error)
      }
    },
    onSuccess: () => {
      queryClient.invalidateQueries({ queryKey: promptsQueryKeys.all })
      queryClient.invalidateQueries({ queryKey: foldersQueryKeys.all })
      toast.success('Moved to trash')
    },
  })
}

export function useRestorePrompt() {
  const queryClient = useQueryClient()
  return useMutation({
    mutationFn: async (id: number) => {
      const result = await commands.restorePrompt(id)
      if (result.status === 'error') {
        toast.error('Failed to restore prompt', { description: result.error })
        throw new Error(result.error)
      }
      return result.data
    },
    onSuccess: () => {
      queryClient.invalidateQueries({ queryKey: promptsQueryKeys.all })
      queryClient.invalidateQueries({ queryKey: foldersQueryKeys.all })
      toast.success('Prompt restored')
    },
  })
}

export function usePermanentlyDeletePrompt() {
  const queryClient = useQueryClient()
  return useMutation({
    mutationFn: async (id: number) => {
      const result = await commands.permanentlyDeletePrompt(id)
      if (result.status === 'error') {
        toast.error('Failed to delete prompt', { description: result.error })
        throw new Error(result.error)
      }
    },
    onSuccess: () => {
      queryClient.invalidateQueries({ queryKey: promptsQueryKeys.all })
      toast.success('Permanently deleted')
    },
  })
}

export function useEmptyTrash() {
  const queryClient = useQueryClient()
  return useMutation({
    mutationFn: async () => {
      const result = await commands.emptyTrash()
      if (result.status === 'error') {
        toast.error('Failed to empty trash', { description: result.error })
        throw new Error(result.error)
      }
      return result.data
    },
    onSuccess: () => {
      queryClient.invalidateQueries({ queryKey: promptsQueryKeys.all })
      toast.success('Trash emptied')
    },
  })
}

export function useMovePromptToFolder() {
  const queryClient = useQueryClient()
  return useMutation({
    mutationFn: async ({
      promptId,
      folderId,
    }: {
      promptId: number
      folderId: number | null
    }) => {
      const result = await commands.movePromptToFolder(promptId, folderId)
      if (result.status === 'error') {
        toast.error('Failed to move prompt', { description: result.error })
        throw new Error(result.error)
      }
      return result.data
    },
    onSuccess: () => {
      queryClient.invalidateQueries({ queryKey: promptsQueryKeys.all })
      queryClient.invalidateQueries({ queryKey: foldersQueryKeys.all })
    },
  })
}
