// src/lib/api.ts
import axios from 'axios';
import { API_URL } from '../config';


export const api = axios.create({
  baseURL: API_URL,
  headers: {
    "Content-Type": "application/json",
  },
});

// --- INTERCEPTEUR REQUÊTE ---
api.interceptors.request.use((config) => {
  if (typeof window !== "undefined") {
    const token = localStorage.getItem("grabuge_token");
    if (token && config.headers) {
      config.headers.Authorization = `Bearer ${token}`;
    }
  }

  const fullUrl = `${config.baseURL || ''}${config.url}`;
  return config;
});

// --- INTERCEPTEUR RÉPONSE ---
api.interceptors.response.use(
  (response) => response,
  (error) => {
    if (typeof window !== "undefined" && error.response?.status === 401) {
      console.warn("Session expirée (401), déconnexion...");
      localStorage.removeItem("grabuge_token");
      window.location.href = "/";
    }
    
    if (error.response) {
        console.error(`[❌ API ERROR ${error.response.status}]`, error.response.data);
    } else {
        console.error(`[❌ NETWORK ERROR] Impossible de joindre ${API_URL}`);
    }

    return Promise.reject(error);
  }
);