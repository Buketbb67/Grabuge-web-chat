"use client";

import { useState, useEffect } from "react";
import { useRouter } from "next/navigation";

// Services & Hooks
import { ServerService } from "../../services/server.service";
import { ChannelService } from "../../services/channel.service";
import { UserService } from "../../services/user.service";
import { useChatSocket } from "../../hooks/useChatSocket";
import { User, Channel, Server } from "../../types/chat";

// UI Components
import SidebarNavigation from "../../components/chat/SidebarNavigation";
import UserList from "../../components/chat/UserList";
import ChatWindow from "../../components/chat/ChatWindow";
import ContextMenu, { ContextMenuPosition } from "../../components/ui/ContextMenu";

// Nouveaux composants extraits
import ChatHeader from "../../components/chat/ChatHeader";
import ChatModals from "../../components/chat/ChatModals";

export default function ChatPage() {
  const router = useRouter();
  
  // -- DATA STATES --
  const [token, setToken] = useState<string | null>(null);
  const [servers, setServers] = useState<Server[]>([]);
  const [channels, setChannels] = useState<Channel[]>([]);
  const [usersList, setUsersList] = useState<User[]>([]); 

  const [currentServerId, setCurrentServerId] = useState<number | null>(null);
  const [currentChannelId, setCurrentChannelId] = useState<number | null>(null);
  const [currentUser, setCurrentUser] = useState<User | undefined>(undefined);

  // -- UI STATES --
  const [modals, setModals] = useState({
    createChannel: false,
    createServer: false,
    joinServer: false,
    rename: false
  });
  
  const [renameTarget, setRenameTarget] = useState<{id: number, type: 'channel'|'server'} | null>(null);
  const [inputValue, setInputValue] = useState("");
  const [contextMenu, setContextMenu] = useState<ContextMenuPosition | null>(null);

  const closeAllModals = () => {
    setModals({ createChannel: false, createServer: false, joinServer: false, rename: false });
    setInputValue("");
  };

  // 1. INITIALISATION
  useEffect(() => {
    const storedToken = localStorage.getItem("grabuge_token");
    if (!storedToken) { router.push("/"); return; }
    setToken(storedToken);

    const initData = async () => {
      try {
        const base64Url = storedToken.split('.')[1];
        const base64 = base64Url.replace(/-/g, '+').replace(/_/g, '/');
        const payload = JSON.parse(decodeURIComponent(window.atob(base64).split('').map(c => '%' + ('00' + c.charCodeAt(0).toString(16)).slice(-2)).join('')));
        const userId = parseInt(payload.sub);

        try {
            const userProfile = await UserService.getMe();
            // On s'assure que l'ID est bien un nombre
            setCurrentUser({ ...userProfile, id: Number(userId) });
        } catch {
            setCurrentUser({ id: Number(userId), username: `User_${userId}`, isOnline: true });
        }

        const userServers = await ServerService.getUserServers(userId);
        setServers(userServers);
        if (userServers.length > 0) setCurrentServerId(userServers[0].id);
      } catch (e) {
        console.error(e);
        router.push("/");
      }
    };
    initData();
  }, [router]);

  // 2. LOAD SERVER CONTENT
  useEffect(() => {
    if (!currentServerId) return;
    const loadServerData = async () => {
      try {
        const serverChannels = await ChannelService.getServerChannels(currentServerId);
        setChannels(serverChannels);
        if (serverChannels.length > 0) setCurrentChannelId(serverChannels[0].id);
        else setCurrentChannelId(null);

        const members = await ServerService.getServerMembers(currentServerId);
        setUsersList(members);
      } catch {
        setChannels([]);
        setUsersList([]);
      }
    };
    loadServerData();
  }, [currentServerId]);

  const { messages, isConnected, sendMessage, isTyping, sendTyping, deleteMessage } = useChatSocket(token, currentChannelId || 0);
  const currentChannel = channels.find(c => c.id === currentChannelId);
  const currentServer = servers.find(s => s.id === currentServerId);
  const myActiveRole = (currentServer?.role || 'member').toLowerCase();

  // -- HANDLERS --

  const handleJoinServer = async () => {
    if (!inputValue.trim()) return;
    try {
        await ServerService.joinServerByInvite(inputValue.trim());
        if (currentUser) {
            const userServers = await ServerService.getUserServers(currentUser.id);
            setServers(userServers);
        }
        closeAllModals();
    } catch (e) {
        alert("Failed to join. Invalid code?");
    }
  };

  const handleCreateServer = async () => {
    if (!inputValue.trim() || !currentUser) return;
    const newServer = await ServerService.createServer(inputValue);
    setServers([...servers, newServer]);
    setCurrentServerId(newServer.id);
    closeAllModals();
  };

  const handleCreateChannel = async () => {
    if (!inputValue.trim() || !currentServerId) return;
    const newChannel = await ChannelService.createChannel(currentServerId, inputValue);
    setChannels([...channels, newChannel]);
    setCurrentChannelId(newChannel.id);
    closeAllModals();
  };

  const handleRenameConfirm = async () => {
    if (!renameTarget || !inputValue.trim()) return;
    if (renameTarget.type === 'server') {
        setServers(prev => prev.map(s => s.id === renameTarget.id ? { ...s, name: inputValue } : s));
        await ServerService.renameServer(renameTarget.id, inputValue);
    } else {
        setChannels(prev => prev.map(c => c.id === renameTarget.id ? { ...c, name: inputValue } : c));
        await ChannelService.renameChannel(renameTarget.id, inputValue);
    }
    closeAllModals();
    setRenameTarget(null);
  };

  // -- CONTEXT MENU --

  const handleContextMenu = async (e: React.MouseEvent, type: 'channel' | 'server' | 'user', id: number) => {
    e.preventDefault();
    
    let detectedRole = 'member';

    // LOGIQUE DE DETECTION ROBUSTE
    if (type === 'server' && currentUser) {
        try {
            const members = await ServerService.getServerMembers(id);
            
            // FIX: Comparaison convertie en String pour éviter les soucis (1 vs "1")
            const me = members.find(u => String(u.id) === String(currentUser.id));
            
            if (me && me.role) {
                detectedRole = me.role.toLowerCase();
                // DEBUG: Regarde ta console pour confirmer que le rôle est bien trouvé
                console.log(`[Role Check] Server: ${id}, User: ${currentUser.id}, Found Role: ${detectedRole}`);
            } else {
                console.warn(`[Role Check] User ${currentUser.id} not found in members list of server ${id}.`, members);
            }
        } catch (err) {
            console.error("Impossible de récupérer le rôle", err);
        }
    } else {
        detectedRole = myActiveRole;
    }

    setContextMenu({ x: e.pageX, y: e.pageY, type, id, userRole: detectedRole });
  };

  const handleContextMenuAction = async (action: string, id: number, type: 'channel' | 'server' | 'user') => {
    setContextMenu(null);

    // USER
    if (type === 'user') {
        if (myActiveRole === 'member') return; 
        const targetUser = usersList.find(u => u.id === id);
        if (!targetUser) return;
        if (targetUser.role?.toLowerCase() === 'owner') { alert("ACCESS_DENIED: Cannot target Owner."); return; }
        if (myActiveRole === 'admin' && targetUser.role?.toLowerCase() === 'admin') { alert("ACCESS_DENIED"); return; }

        try {
            if (action === 'ban') { if(confirm(`BAN ${targetUser.username}?`)) await ServerService.updateMemberRole(currentServerId!, id, "Banned"); } 
            else if (action === 'promote') await ServerService.updateMemberRole(currentServerId!, id, "Admin");
            else if (action === 'demote') await ServerService.updateMemberRole(currentServerId!, id, "Member");
            const members = await ServerService.getServerMembers(currentServerId!);
            setUsersList(members);
        } catch(e) { console.error(e); }
        return;
    }

    // SERVER
    if (type === 'server') {
        if (action === 'invite') {
            try {
                const code = await ServerService.createInvite(id);
                await navigator.clipboard.writeText(code);
                alert(`INVITE CODE [ ${code} ] COPIED!`);
            } catch { alert("Error generating invite."); }
            return;
        }

        if (action === 'leave') {
            if(!confirm("LEAVE SERVER?")) return;
            setServers(prev => prev.filter(s => s.id !== id));
            if(currentServerId === id) setCurrentServerId(null);
            await ServerService.leaveServer(id);
        } 
        
        else if (action === 'delete') {
            if(!confirm(`DESTROY SERVER PERMANENTLY?`)) return;
            try {
                await ServerService.deleteServer(id);
                setServers(prev => prev.filter(s => s.id !== id));
                if(currentServerId === id) setCurrentServerId(null);
            } catch (e) {
                alert("DELETE FAILED: Server returned error.");
            }
        } 
        
        else if (action === 'rename') {
            setRenameTarget({ id, type: 'server' });
            setInputValue(""); 
            setModals(prev => ({...prev, rename: true}));
        }
        return;
    }

    // CHANNEL
    if (type === 'channel') {
        if (myActiveRole === 'member') return;
        if (action === 'delete') {
             setChannels(prev => prev.filter(c => c.id !== id));
             await ChannelService.deleteChannel(id);
        } else if (action === 'rename') {
             setRenameTarget({ id, type: 'channel' });
             setInputValue("");
             setModals(prev => ({...prev, rename: true}));
        }
    }
  };

  if (!token) return null;

  return (
    <main className="h-screen w-full bg-grabuge-black flex flex-col overflow-hidden text-grabuge-white" onClick={() => setContextMenu(null)}>
       <ChatHeader isConnected={isConnected} currentUser={currentUser} onLogout={() => { localStorage.removeItem("grabuge_token"); router.push("/"); }} />

       <div className="flex-1 flex overflow-hidden">
          <aside className="w-64 shrink-0 hidden md:block relative z-10">
            <SidebarNavigation 
              servers={servers} channels={channels} currentUser={currentUser}
              currentServerId={currentServerId || 0} currentChannelId={currentChannelId || 0}
              myRole={myActiveRole}
              onSelectServer={setCurrentServerId} onSelectChannel={setCurrentChannelId}
              onCreateChannel={() => { setInputValue(""); setModals(p => ({...p, createChannel: true})); }}
              onCreateServer={() => { setInputValue(""); setModals(p => ({...p, createServer: true})); }}
              onJoinServer={() => { setInputValue(""); setModals(p => ({...p, joinServer: true})); }}
              onContextMenu={handleContextMenu}
            />
          </aside>
          
          <section className="flex-1 min-w-0 flex flex-col">
            {currentChannel ? (
                <ChatWindow 
                  channel={currentChannel} messages={messages}
                  onSendMessage={sendMessage} onSendTyping={sendTyping} isTyping={isTyping}
                  currentUser={currentUser} onDeleteMessage={deleteMessage}
                />
             ) : (
                <div className="flex-1 flex items-center justify-center text-gray-500 font-mono">NO_SIGNAL</div>
             )}
          </section>

          <aside className="w-64 shrink-0 hidden lg:block border-l-3 border-grabuge-white bg-grabuge-black">
            <UserList users={usersList} onContextMenu={handleContextMenu} />
          </aside>
       </div>

       <ChatModals 
          isCreateChannelOpen={modals.createChannel} isCreateServerOpen={modals.createServer}
          isJoinServerOpen={modals.joinServer} isRenameOpen={modals.rename}
          closeAll={closeAllModals}
          onCreateChannel={handleCreateChannel} onCreateServer={handleCreateServer}
          onJoinServer={handleJoinServer} onRename={handleRenameConfirm}
          inputValue={inputValue} setInputValue={setInputValue}
       />

       {contextMenu && <ContextMenu position={contextMenu} onClose={() => setContextMenu(null)} onAction={handleContextMenuAction} />}
    </main>
  );
}