import React, { useState } from 'react';
import { Channel, Server, User } from '../../types/chat';

// Sous-composants internes
import ChannelListView from './views/ChannelsListView';
import ServerListView from './views/ServerListView';

interface SidebarNavigationProps {
  // Data
  servers: Server[];
  channels: Channel[];
  currentUser?: User;
  
  // State
  currentServerId: number;
  currentChannelId: number;
  
  // Actions
  onSelectServer: (id: number) => void;
  onSelectChannel: (id: number) => void;
  onCreateChannel: () => void;
  onCreateServer: () => void;
  
  // NOUVEAU : Prop pour remonter le click droit
  onContextMenu: (e: React.MouseEvent, type: 'channel' | 'server', id: number) => void;
}

export default function SidebarNavigation({
  servers,
  channels,
  currentUser,
  currentServerId,
  currentChannelId,
  onSelectServer,
  onSelectChannel,
  onCreateChannel,
  onCreateServer,
  onContextMenu
}: SidebarNavigationProps) {
  const [isFlipped, setIsFlipped] = useState(false);

  // Le serveur actuel pour l'affichage du titre
  const activeServer = servers.find(s => s.id === currentServerId);

  return (
    <div className="group w-64 h-full perspective-1000 bg-grabuge-black">
      {/* Container 3D qui va pivoter */}
      <div 
        className={`
          relative w-full h-full transition-transform duration-700 transform-style-3d
          ${isFlipped ? 'rotate-y-180' : ''}
        `}
      >
        
        {/* --- FACE A (DEVANT) : CHANNELS --- */}
        <div className="absolute w-full h-full backface-hidden">
          <div className="flex flex-col h-full bg-grabuge-black border-r-3 border-grabuge-white">
            
            {/* Header avec bouton Switch */}
            <div className="p-4 border-b-3 border-grabuge-white bg-grabuge-surface flex justify-between items-center">
              <div>
                <h2 className="font-display font-black italic text-xl text-grabuge-white tracking-tighter truncate w-32">
                  {activeServer?.name || "SERVER"}
                </h2>
                <div className="font-mono text-[10px] text-gray-500 mt-1">
                  MODE: <span className="text-grabuge-acid">CHANNEL_VIEW</span>
                </div>
              </div>
              <button 
                onClick={() => setIsFlipped(true)}
                className="p-1 border border-grabuge-white hover:bg-grabuge-white hover:text-black transition-colors group/btn"
                title="Switch to Server List"
              >
                {/* Icone Switch */}
                <svg xmlns="http://www.w3.org/2000/svg" fill="none" viewBox="0 0 24 24" strokeWidth={1.5} stroke="currentColor" className="w-5 h-5">
                  <path strokeLinecap="round" strokeLinejoin="round" d="M7.5 21 3 16.5m0 0L7.5 12M3 16.5h13.5m0-13.5L21 7.5m0 0L16.5 12M21 7.5H7.5" />
                </svg>
              </button>
            </div>

            {/* Liste des Channels */}
            <ChannelListView 
              channels={channels}
              currentChannelId={currentChannelId}
              onSelectChannel={onSelectChannel}
              onContextMenu={onContextMenu} // Passage du handler
            />

            {/* Bouton Create CHANNEL */}
            {currentUser?.isAdmin && (
              <div className="p-3 border-t-3 border-grabuge-white bg-grabuge-black mt-auto">
                <button
                  onClick={onCreateChannel}
                  className="w-full py-2 bg-grabuge-surface border-2 border-dashed border-gray-600 text-gray-400 font-mono text-xs hover:border-grabuge-acid hover:text-grabuge-acid hover:bg-black transition-colors"
                >
                  + CREATE_CHANNEL
                </button>
              </div>
            )}
          </div>
        </div>

        {/* --- FACE B (DERRIÈRE) : SERVERS --- */}
        <div className="absolute w-full h-full backface-hidden rotate-y-180">
          <div className="flex flex-col h-full bg-grabuge-surface border-r-3 border-grabuge-acid">
            
            {/* Header Back */}
            <div className="p-4 border-b-3 border-grabuge-acid bg-black">
              <div className="flex justify-between items-center">
                <div>
                  <h2 className="font-display font-black italic text-xl text-grabuge-acid tracking-tighter">
                    NET_MAP
                  </h2>
                  <div className="font-mono text-[10px] text-gray-500 mt-1">
                    MODE: <span className="text-white">SERVER_LIST</span>
                  </div>
                </div>
                <button 
                  onClick={() => setIsFlipped(false)}
                  className="p-1 border border-grabuge-acid text-grabuge-acid hover:bg-grabuge-acid hover:text-black transition-colors"
                  title="Back to Channels"
                >
                  <svg xmlns="http://www.w3.org/2000/svg" fill="none" viewBox="0 0 24 24" strokeWidth={1.5} stroke="currentColor" className="w-5 h-5">
                    <path strokeLinecap="round" strokeLinejoin="round" d="M9 15L3 9m0 0l6-6M3 9h12a6 6 0 010 12h-3" />
                  </svg>
                </button>
              </div>
            </div>

            {/* Liste des Serveurs */}
            <ServerListView 
              servers={servers}
              currentServerId={currentServerId}
              onSelectServer={(id) => {
                onSelectServer(id);
                setIsFlipped(false); // Retour auto aux channels après sélection
              }}
              onContextMenu={onContextMenu} // Passage du handler
            />

            {/* Bouton Create SERVER */}
            <div className="p-3 border-t-3 border-grabuge-acid bg-black mt-auto">
              <button
                onClick={onCreateServer}
                className="w-full py-2 bg-black border-2 border-solid border-grabuge-acid text-grabuge-acid font-mono text-xs font-bold uppercase hover:bg-grabuge-acid hover:text-black transition-all shadow-hard-acid"
              >
                + DEPLOY_SERVER
              </button>
            </div>

          </div>
        </div>

      </div>
    </div>
  );
}