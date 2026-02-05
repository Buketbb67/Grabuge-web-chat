// src/components/chat/InviteCodeModal.tsx
import React from 'react';
import { Invite } from '../../types/chat';

interface InviteCodeModalProps {
  invite: Invite;
  onClose: () => void;
}

export default function InviteCodeModal({ invite, onClose }: InviteCodeModalProps) {
  return (
    <div 
      className="fixed inset-0 bg-black/90 z-50 flex items-center justify-center font-mono"
      onClick={onClose}
    >
      <div 
        className="bg-grabuge-black p-8 border border-grabuge-white shadow-hard max-w-lg w-full text-center relative"
        onClick={e => e.stopPropagation()}
      >
        <button onClick={onClose} className="absolute top-3 right-3 text-gray-500 hover:text-grabuge-white text-xl">
          [X]
        </button>

        <h2 className="text-xl text-grabuge-acid mb-4 uppercase">ACCESS_KEY_GENERATED</h2>
        <p className="text-gray-400 text-sm mb-6">Distribute this key with caution. Access is temporary.</p>

        <div className="bg-gray-900 border border-gray-700 p-5 mb-6">
          <p className="text-gray-500 text-xs mb-2 uppercase">ACCESS_CODE</p>
          <p className="text-3xl text-grabuge-white font-bold tracking-widest break-all select-all">
            {invite.code}
          </p>
        </div>

        <div className="bg-gray-900 border border-gray-700 p-4">
          <p className="text-gray-500 text-xs mb-2 uppercase">EXPIRATION_DELAY</p>
          <p className="text-lg text-grabuge-acid">
            {invite.expires_at}
          </p>
        </div>

        <p className="text-xs text-gray-600 mt-6 uppercase">Note: Key will self-destruct after delay.</p>
      </div>
    </div>
  );
}