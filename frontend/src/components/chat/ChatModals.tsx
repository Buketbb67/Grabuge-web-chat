import React from "react";
import Modal from "../ui/Modal";
import Input from "../ui/Input";

interface ChatModalsProps {
  isCreateChannelOpen: boolean;
  isCreateServerOpen: boolean;
  isJoinServerOpen: boolean;
  isRenameOpen: boolean;
  
  closeAll: () => void;
  
  onCreateChannel: () => void;
  onCreateServer: () => void;
  onJoinServer: () => void;
  onRename: () => void;

  inputValue: string;
  setInputValue: (val: string) => void;
}

export default function ChatModals({
  isCreateChannelOpen,
  isCreateServerOpen,
  isJoinServerOpen,
  isRenameOpen,
  closeAll,
  onCreateChannel,
  onCreateServer,
  onJoinServer,
  onRename,
  inputValue,
  setInputValue
}: ChatModalsProps) {

  return (
    <>
       <Modal isOpen={isCreateChannelOpen} onClose={closeAll} title="NEW_FREQUENCY" onConfirm={onCreateChannel} confirmLabel="CREATE">
         <Input autoFocus placeholder="e.g. general-chat" value={inputValue} onChange={(e) => setInputValue(e.target.value)} className="w-full" />
       </Modal>
       
       <Modal isOpen={isCreateServerOpen} onClose={closeAll} title="DEPLOY_SERVER" onConfirm={onCreateServer} confirmLabel="DEPLOY">
         <Input autoFocus placeholder="e.g. The Underground" value={inputValue} onChange={(e) => setInputValue(e.target.value)} className="w-full" />
       </Modal>
       
       <Modal isOpen={isJoinServerOpen} onClose={closeAll} title="ACCESS_TERMINAL" onConfirm={onJoinServer} confirmLabel="CONNECT">
         <div className="space-y-4">
             <p className="font-mono text-xs text-gray-400">Enter Access Code (10 chars):</p>
             <Input autoFocus placeholder="e.g. X8J9L2P4M1" value={inputValue} onChange={(e) => setInputValue(e.target.value)} className="w-full" maxLength={15} />
         </div>
       </Modal>

       <Modal isOpen={isRenameOpen} onClose={closeAll} title="RENAME_ENTITY" onConfirm={onRename} confirmLabel="UPDATE">
         <Input autoFocus placeholder="New name..." value={inputValue} onChange={(e) => setInputValue(e.target.value)} className="w-full" />
       </Modal>
    </>
  );
}