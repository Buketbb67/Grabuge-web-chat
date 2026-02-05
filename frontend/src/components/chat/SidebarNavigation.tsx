import React, { useState } from 'react';
import { Channel, Server, User } from '../../types/chat';
import ChannelListView from './views/ChannelsListView';
import ServerListView from './views/ServerListView';

interface SidebarNavigationProps {
  servers: Server[];
  channels: Channel[];
  currentUser?: User;
  currentServerId: number;
  currentChannelId: number;
  // NOUVEAU PROP : Le rôle de l'utilisateur sur le serveur actif
  myRole: string; 
  
  onSelectServer: (id: number) => void;
  onSelectChannel: (id: number) => void;
  onCreateChannel: () => void;
  onCreateServer: () => void;
  onJoinServer: () => void;
  onContextMenu: (e: React.MouseEvent, type: 'channel' | 'server', id: number) => void;
}

export default function SidebarNavigation({
  servers,
  channels,
  currentUser,
  currentServerId,
  currentChannelId,
  myRole, // Récupération
  onSelectServer,
  onSelectChannel,
  onCreateChannel,
  onCreateServer,
  onJoinServer,
  onContextMenu
}: SidebarNavigationProps) {
  
  const [isFlipped, setIsFlipped] = useState(true);
  const activeServer = servers.find(s => s.id === currentServerId);

  // Normalisation du rôle pour comparaison facile
  const role = myRole.toLowerCase();
  const canManageChannels = role === 'owner' || role === 'admin';

  return (
    <div className="group w-64 h-full perspective-1000 bg-grabuge-black">
      <div className={`relative w-full h-full transition-transform duration-700 transform-style-3d ${isFlipped ? 'rotate-y-180' : ''}`}>
        
        {/* FACE A: CHANNELS */}
        <div className="absolute w-full h-full backface-hidden">
          <div className="flex flex-col h-full bg-grabuge-black border-r-3 border-grabuge-white">
            <div className="p-4 border-b-3 border-grabuge-white bg-grabuge-surface flex justify-between items-center">
              <div className="overflow-hidden">
                <h2 className="font-display font-black italic text-xl text-grabuge-white tracking-tighter truncate">
                  {activeServer?.name || "SERVER"}
                </h2>
                <div className="font-mono text-[10px] text-gray-500 mt-1 uppercase">
                  ROLE: <span className="text-grabuge-acid">{role}</span>
                </div>
              </div>
              <button onClick={() => setIsFlipped(true)} className="p-1 border border-grabuge-white hover:bg-grabuge-white hover:text-black transition-colors shrink-0 ml-2">
                <svg xmlns="http://www.w3.org/2000/svg" fill="none" viewBox="0 0 24 24" strokeWidth={1.5} stroke="currentColor" className="w-5 h-5"><path strokeLinecap="round" strokeLinejoin="round" d="M8.25 6.75h12M8.25 12h12m-12 5.25h12M3.75 6.75h.007v.008H3.75V6.75zm.375 0a.375.375 0 11-.75 0 .375.375 0 01.75 0zM3.75 12h.007v.008H3.75V12zm.375 0a.375.375 0 11-.75 0 .375.375 0 01.75 0zm-.375 5.25h.007v.008H3.75v-.008zm.375 0a.375.375 0 11-.75 0 .375.375 0 01.75 0z" /></svg>
              </button>
            </div>
            
            <ChannelListView channels={channels} currentChannelId={currentChannelId} onSelectChannel={onSelectChannel} onContextMenu={onContextMenu} />
            
            {/* BOUTON CREATE CHANNEL (Seulement si Admin/Owner) */}
            {canManageChannels && (
              <div className="p-3 border-t-3 border-grabuge-white bg-grabuge-black mt-auto">
                <button onClick={onCreateChannel} className="w-full py-2 bg-grabuge-surface border-2 border-dashed border-gray-600 text-gray-400 font-mono text-xs hover:border-grabuge-acid hover:text-grabuge-acid hover:bg-black transition-colors">
                  + CREATE_CHANNEL
                </button>
              </div>
            )}
          </div>
        </div>

        {/* FACE B: SERVERS */}
        <div className="absolute w-full h-full backface-hidden rotate-y-180">
          <div className="flex flex-col h-full bg-grabuge-surface border-r-3 border-grabuge-acid">
            <div className="p-4 border-b-3 border-grabuge-acid bg-black flex justify-between items-center">
               <div>
                  <h2 className="font-display font-black italic text-xl text-grabuge-acid tracking-tighter">NET_MAP</h2>
                  <div className="font-mono text-[10px] text-gray-500 mt-1">MODE: <span className="text-white">SERVER_LIST</span></div>
               </div>
               <button onClick={() => setIsFlipped(false)} className="p-1 border border-grabuge-acid text-grabuge-acid hover:bg-grabuge-acid hover:text-black transition-colors">
                  <svg xmlns="http://www.w3.org/2000/svg" fill="none" viewBox="0 0 24 24" strokeWidth={1.5} stroke="currentColor" className="w-5 h-5"><path strokeLinecap="round" strokeLinejoin="round" d="M9 15L3 9m0 0l6-6M3 9h12a6 6 0 010 12h-3" /></svg>
               </button>
            </div>

            <ServerListView 
              servers={servers} 
              currentServerId={currentServerId} 
              onSelectServer={(id) => { onSelectServer(id); setIsFlipped(false); }} 
              onContextMenu={onContextMenu} 
            />

            <div className="p-3 border-t-3 border-grabuge-acid bg-black mt-auto space-y-2">
              <button onClick={onJoinServer} className="w-full py-2 bg-black border border-grabuge-acid text-grabuge-acid font-mono text-xs hover:bg-grabuge-acid/10 transition-all">
                [ JOIN_SERVER_ID ]
              </button>
              <button onClick={onCreateServer} className="w-full py-2 bg-grabuge-acid text-black font-mono text-xs font-bold uppercase hover:bg-white transition-all shadow-hard-acid">
                + DEPLOY_SERVER
              </button>
            </div>

          </div>
        </div>

      </div>
    </div>
  );
}