import { useQuery, useMutation, useQueryClient } from '@tanstack/react-query'
import { toast } from 'sonner'
import { logger } from '@/lib/logger'
import {
  commands,
  type Prompt,
  type CreatePrompt,
  type UpdatePrompt,
} from '@/lib/tauri-bindings'

export const promptsQueryKeys = {
  all: ['prompts'] as const,
  list: (filters?: string[]) =>
    [...promptsQueryKeys.all, 'list', filters] as const,
  detail: (id: number) => [...promptsQueryKeys.all, 'detail', id] as const,
  labels: () => [...promptsQueryKeys.all, 'labels'] as const,
}

export function usePrompts(labelFilter?: string[]) {
  return useQuery({
    queryKey: promptsQueryKeys.list(labelFilter),
    queryFn: async (): Promise<Prompt[]> => {
      logger.debug('Loading prompts', { labelFilter })
      const result = await commands.listPrompts(labelFilter ?? null)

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

      if (result.status === 'error') {
        throw new Error(result.error)
      }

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

      if (result.status === 'error') {
        throw new Error(result.error)
      }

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
        logger.error('Failed to delete prompt', { error: result.error })
        toast.error('Failed to delete prompt', { description: result.error })
        throw new Error(result.error)
      }
    },
    onSuccess: () => {
      queryClient.invalidateQueries({ queryKey: promptsQueryKeys.all })
      toast.success('Prompt deleted')
    },
  })
}
