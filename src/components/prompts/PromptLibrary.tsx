import { createContext, useContext, useState } from 'react'
import { useTranslation } from 'react-i18next'
import { Library } from 'lucide-react'
import {
  Empty,
  EmptyHeader,
  EmptyMedia,
  EmptyTitle,
  EmptyDescription,
} from '@/components/ui/empty'
import { Button } from '@/components/ui/button'
import { usePrompts, useLabels } from '@/services/prompts'
import { PromptList } from './PromptList'
import { PromptForm } from './PromptForm'
import { PromptDetail } from './PromptDetail'

type View = 'detail' | 'create' | 'edit'

interface PromptLibraryContextValue {
  selectedId: number | null
  view: View
  activeFilters: string[]
  setSelectedId: (id: number | null) => void
  setView: (view: View) => void
  setActiveFilters: React.Dispatch<React.SetStateAction<string[]>>
}

const PromptLibraryContext = createContext<PromptLibraryContextValue | null>(
  null
)

function usePromptLibraryContext() {
  const ctx = useContext(PromptLibraryContext)
  if (!ctx) {
    throw new Error('Must be used within PromptLibraryProvider')
  }
  return ctx
}

/**
 * Provider component that holds shared state between sidebar and content.
 */
export function PromptLibraryProvider({
  children,
}: {
  children: React.ReactNode
}) {
  const [selectedId, setSelectedId] = useState<number | null>(null)
  const [view, setView] = useState<View>('detail')
  const [activeFilters, setActiveFilters] = useState<string[]>([])

  return (
    <PromptLibraryContext.Provider
      value={{
        selectedId,
        view,
        activeFilters,
        setSelectedId,
        setView,
        setActiveFilters,
      }}
    >
      {children}
    </PromptLibraryContext.Provider>
  )
}

/**
 * Sidebar content — renders in the LeftSideBar.
 */
export function PromptSidebar() {
  const {
    selectedId,
    activeFilters,
    setSelectedId,
    setView,
    setActiveFilters,
  } = usePromptLibraryContext()

  const { data: prompts = [], isLoading } = usePrompts(
    activeFilters.length > 0 ? activeFilters : undefined
  )
  const { data: labels = [] } = useLabels()

  const handleToggleFilter = (label: string) => {
    setActiveFilters(prev =>
      prev.includes(label) ? prev.filter(l => l !== label) : [...prev, label]
    )
  }

  const handleSelect = (id: number) => {
    setSelectedId(id)
    setView('detail')
  }

  const handleCreate = () => {
    setSelectedId(null)
    setView('create')
  }

  return (
    <PromptList
      prompts={prompts}
      isLoading={isLoading}
      selectedId={selectedId}
      onSelect={handleSelect}
      onCreate={handleCreate}
      labels={labels}
      activeFilters={activeFilters}
      onToggleFilter={handleToggleFilter}
    />
  )
}

/**
 * Main content area — renders in MainWindowContent.
 */
export function PromptContent() {
  const { t } = useTranslation()
  const { selectedId, view, activeFilters, setSelectedId, setView } =
    usePromptLibraryContext()

  const { data: prompts = [] } = usePrompts(
    activeFilters.length > 0 ? activeFilters : undefined
  )

  const selectedPrompt = prompts.find(p => p.id === selectedId) ?? null

  const handleFormDone = () => {
    setView('detail')
  }

  const handleDeleted = () => {
    setSelectedId(null)
    setView('detail')
  }

  const handleCreate = () => {
    setSelectedId(null)
    setView('create')
  }

  return (
    <div className="flex-1 overflow-auto h-full">
      {view === 'create' && <PromptForm onDone={handleFormDone} />}

      {view === 'edit' && selectedPrompt && (
        <PromptForm prompt={selectedPrompt} onDone={handleFormDone} />
      )}

      {view === 'detail' && selectedPrompt && (
        <PromptDetail
          prompt={selectedPrompt}
          onEdit={() => setView('edit')}
          onDeleted={handleDeleted}
        />
      )}

      {view === 'detail' && !selectedPrompt && (
        <Empty className="h-full border-0">
          <EmptyHeader>
            <EmptyMedia variant="icon">
              <Library />
            </EmptyMedia>
            <EmptyTitle>{t('prompts.noPromptsDescription')}</EmptyTitle>
            <EmptyDescription>{t('prompts.noPrompts')}</EmptyDescription>
          </EmptyHeader>
          <Button onClick={handleCreate}>{t('prompts.newPrompt')}</Button>
        </Empty>
      )}
    </div>
  )
}
