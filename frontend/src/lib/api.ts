// src/lib/api.ts
import axios from 'axios';
import { API_URL } from '../config';

// Petit log au chargement du fichier pour vérifier l'import
console.log(`[API INIT] Base URL chargée : ${API_URL}`);

export const api = axios.create({
  baseURL: API_URL,
  headers: {
    "Content-Type": "application/json",
  },
});

// --- INTERCEPTEUR REQUÊTE ---
api.interceptors.request.use((config) => {
  // 1. Vérification SSR : On ne touche au localStorage que si on est dans le navigateur
  if (typeof window !== "undefined") {
    const token = localStorage.getItem("grabuge_token");
    if (token && config.headers) {
      config.headers.Authorization = `Bearer ${token}`;
    }
  }

  // 2. LE MOUCHARD : Affiche l'URL complète dans la console F12
  // C'est ça qui va te dire pourquoi tu as une 404 !
  const fullUrl = `${config.baseURL || ''}${config.url}`;
  console.log(`[🌐 REQUEST] ${config.method?.toUpperCase()} ${fullUrl}`);

  return config;
});

// --- INTERCEPTEUR RÉPONSE ---
api.interceptors.response.use(
  (response) => response,
  (error) => {
    // 3. Vérification SSR ici aussi pour éviter le crash sur window.location
    if (typeof window !== "undefined" && error.response?.status === 401) {
      console.warn("Session expirée (401), déconnexion...");
      localStorage.removeItem("grabuge_token");
      window.location.href = "/";
    }
    
    // Log d'erreur plus clair
    if (error.response) {
        console.error(`[❌ API ERROR ${error.response.status}]`, error.response.data);
    } else {
        console.error(`[❌ NETWORK ERROR] Impossible de joindre ${API_URL}`);
    }

    return Promise.reject(error);
  }
);