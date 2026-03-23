import { createContext, useContext, useState } from 'react'
import { useTranslation } from 'react-i18next'
import { Library } from 'lucide-react'
import {
  ResizablePanelGroup,
  ResizablePanel,
  ResizableHandle,
} from '@/components/ui/resizable'
import {
  Empty,
  EmptyHeader,
  EmptyMedia,
  EmptyTitle,
  EmptyDescription,
} from '@/components/ui/empty'
import { Button } from '@/components/ui/button'
import { usePrompts, useLabels } from '@/services/prompts'
import { FolderSidebar } from './FolderSidebar'
import { PromptList } from './PromptList'
import { PromptForm } from './PromptForm'
import { PromptDetail } from './PromptDetail'

type View = 'detail' | 'create' | 'edit'

export type SidebarView =
  | { type: 'all-prompts' }
  | { type: 'recently-deleted' }
  | { type: 'folder'; folderId: number; folderName: string }

interface PromptLibraryContextValue {
  selectedId: number | null
  view: View
  activeFilters: string[]
  sidebarView: SidebarView
  setSelectedId: (id: number | null) => void
  setView: (view: View) => void
  setActiveFilters: React.Dispatch<React.SetStateAction<string[]>>
  setSidebarView: (view: SidebarView) => void
}

const PromptLibraryContext = createContext<PromptLibraryContextValue | null>(
  null
)

function usePromptLibraryContext() {
  const ctx = useContext(PromptLibraryContext)
  if (!ctx) throw new Error('Must be used within PromptLibraryProvider')
  return ctx
}

export function PromptLibraryProvider({
  children,
}: {
  children: React.ReactNode
}) {
  const [selectedId, setSelectedId] = useState<number | null>(null)
  const [view, setView] = useState<View>('detail')
  const [activeFilters, setActiveFilters] = useState<string[]>([])
  const [sidebarView, setSidebarViewRaw] = useState<SidebarView>({
    type: 'all-prompts',
  })

  const setSidebarView = (sv: SidebarView) => {
    setSidebarViewRaw(sv)
    setSelectedId(null)
    setView('detail')
    setActiveFilters([])
  }

  return (
    <PromptLibraryContext.Provider
      value={{
        selectedId,
        view,
        activeFilters,
        sidebarView,
        setSelectedId,
        setView,
        setActiveFilters,
        setSidebarView,
      }}
    >
      {children}
    </PromptLibraryContext.Provider>
  )
}

/** Sidebar: folder navigation. Renders inside LeftSideBar. */
export function PromptSidebar() {
  const { sidebarView, setSidebarView } = usePromptLibraryContext()
  return (
    <FolderSidebar sidebarView={sidebarView} onViewChange={setSidebarView} />
  )
}

/** Main content: prompt list + detail split. Renders inside MainWindowContent. */
export function PromptContent() {
  const { t } = useTranslation()
  const {
    selectedId,
    view,
    activeFilters,
    sidebarView,
    setSelectedId,
    setView,
    setActiveFilters,
  } = usePromptLibraryContext()

  const isDeleted = sidebarView.type === 'recently-deleted'
  const folderId =
    sidebarView.type === 'folder' ? sidebarView.folderId : undefined

  const { data: prompts = [], isLoading } = usePrompts(
    activeFilters.length > 0 ? activeFilters : undefined,
    folderId ?? null,
    isDeleted
  )
  const { data: labels = [] } = useLabels()

  const selectedPrompt = prompts.find(p => p.id === selectedId) ?? null

  const listTitle =
    sidebarView.type === 'folder'
      ? sidebarView.folderName
      : sidebarView.type === 'recently-deleted'
        ? t('folders.recentlyDeleted')
        : t('folders.allPrompts')

  const handleSelect = (id: number) => {
    setSelectedId(id)
    setView('detail')
  }

  const handleCreate = () => {
    setSelectedId(null)
    setView('create')
  }

  const handleFormDone = () => setView('detail')

  const handleDeleted = () => {
    setSelectedId(null)
    setView('detail')
  }

  const handleToggleFilter = (label: string) => {
    setActiveFilters(prev =>
      prev.includes(label) ? prev.filter(l => l !== label) : [...prev, label]
    )
  }

  return (
    <ResizablePanelGroup direction="horizontal" className="h-full">
      <ResizablePanel defaultSize={35} minSize={20} maxSize={50}>
        <PromptList
          prompts={prompts}
          isLoading={isLoading}
          selectedId={selectedId}
          onSelect={handleSelect}
          onCreate={handleCreate}
          labels={labels}
          activeFilters={activeFilters}
          onToggleFilter={handleToggleFilter}
          title={listTitle}
          showCreate={!isDeleted}
        />
      </ResizablePanel>

      <ResizableHandle />

      <ResizablePanel defaultSize={65} minSize={30}>
        <div className="h-full overflow-auto">
          {view === 'create' && (
            <PromptForm onDone={handleFormDone} folderId={folderId ?? null} />
          )}

          {view === 'edit' && selectedPrompt && (
            <PromptForm prompt={selectedPrompt} onDone={handleFormDone} />
          )}

          {view === 'detail' && selectedPrompt && (
            <PromptDetail
              prompt={selectedPrompt}
              onEdit={() => setView('edit')}
              onDeleted={handleDeleted}
              isTrashView={isDeleted}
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
              {!isDeleted && (
                <Button onClick={handleCreate}>{t('prompts.newPrompt')}</Button>
              )}
            </Empty>
          )}
        </div>
      </ResizablePanel>
    </ResizablePanelGroup>
  )
}
