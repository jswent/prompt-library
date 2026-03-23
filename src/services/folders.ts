import { useQuery, useMutation, useQueryClient } from '@tanstack/react-query'
import { toast } from 'sonner'
import { logger } from '@/lib/logger'
import {
  commands,
  type Folder,
  type CreateFolder,
  type UpdateFolder,
} from '@/lib/tauri-bindings'
import { promptsQueryKeys } from './prompts'

export const foldersQueryKeys = {
  all: ['folders'] as const,
  list: () => [...foldersQueryKeys.all, 'list'] as const,
}

export function useFolders() {
  return useQuery({
    queryKey: foldersQueryKeys.list(),
    queryFn: async (): Promise<Folder[]> => {
      const result = await commands.listFolders()
      if (result.status === 'error') {
        logger.error('Failed to load folders', { error: result.error })
        throw new Error(result.error)
      }
      return result.data
    },
  })
}

export function useCreateFolder() {
  const queryClient = useQueryClient()

  return useMutation({
    mutationFn: async (input: CreateFolder) => {
      const result = await commands.createFolder(input)
      if (result.status === 'error') {
        toast.error('Failed to create folder', { description: result.error })
        throw new Error(result.error)
      }
      return result.data
    },
    onSuccess: () => {
      queryClient.invalidateQueries({ queryKey: foldersQueryKeys.all })
    },
  })
}

export function useUpdateFolder() {
  const queryClient = useQueryClient()

  return useMutation({
    mutationFn: async (input: UpdateFolder) => {
      const result = await commands.updateFolder(input)
      if (result.status === 'error') {
        toast.error('Failed to update folder', { description: result.error })
        throw new Error(result.error)
      }
      return result.data
    },
    onSuccess: () => {
      queryClient.invalidateQueries({ queryKey: foldersQueryKeys.all })
    },
  })
}

export function useDeleteFolder() {
  const queryClient = useQueryClient()

  return useMutation({
    mutationFn: async (id: number) => {
      const result = await commands.deleteFolder(id)
      if (result.status === 'error') {
        toast.error('Failed to delete folder', { description: result.error })
        throw new Error(result.error)
      }
    },
    onSuccess: () => {
      queryClient.invalidateQueries({ queryKey: foldersQueryKeys.all })
      queryClient.invalidateQueries({ queryKey: promptsQueryKeys.all })
    },
  })
}
