import axios from 'axios';
import { API_URL } from '../config';

// --- CONFIGURATION DEBUG ---
// Change cette variable sur 'true' pour activer la traçabilité totale
const DEBUG_MODE = true; 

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

  // LOGS SORTANTS (TX)
  if (DEBUG_MODE) {
    const method = config.method?.toUpperCase();
    const url = config.url;
    console.log(
      `%c[📡 API_TX] ${method} %c${url}`,
      "color: #E6FF00; font-weight: bold; background: #000; padding: 2px 5px;", 
      "color: #fff; background: #222; padding: 2px 5px;"
    );
    if (config.data) {
      console.log("%c[📦 PAYLOAD]", "color: #00DBFF; font-weight: bold;", config.data);
    }
  }

  return config;
});

// --- INTERCEPTEUR RÉPONSE ---
api.interceptors.response.use(
  (response) => {
    // LOGS ENTRANTS RÉUSSIS (RX OK)
    if (DEBUG_MODE) {
        console.log(
          `%c[✅ API_RX] ${response.status} ${response.config.url}`, 
          "color: #00FF41; font-weight: bold;", 
          response.data
        );
    }
    return response;
  },
  (error) => {
    const status = error.response?.status;
    const data = error.response?.data;

    if (typeof window !== "undefined" && status === 401) {
      console.warn("Session expirée (401), déconnexion...");
      localStorage.removeItem("grabuge_token");
      window.location.href = "/";
    }
    
    // LOGS D'ERREUR (RX FAIL)
    if (error.response) {
        console.error(
          `%c[❌ API_FAIL ${status}] %c${error.config.url}`, 
          "color: #FF003C; font-weight: bold; background: #000; padding: 2px 5px;",
          "color: #FF003C;",
          data
        );
    } else {
        console.error(`%c[❌ NETWORK_ERROR] %cImpossible de joindre ${API_URL}`, "color: #FF003C; font-weight: bold;", "");
    }

    return Promise.reject(error);
  }
);