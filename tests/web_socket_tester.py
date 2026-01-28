import socketio
import time

# 1. Création du client (L'équivalent de ton navigateur)
# logger=True permet de voir tous les paquets passer (très utile pour débugger)
sio = socketio.Client(logger=True, engineio_logger=True)

# --- DÉFINITION DES RÉACTIONS (CALLBACKS) ---

@sio.event
def connect():
    print(f"✅ [CLIENT] Connecté au serveur avec l'ID de session: {sio.sid}")
    
    # Une fois connecté, on rejoint immédiatement un channel
    print("➡ [CLIENT] Envoi de la demande 'join_channel'...")
    sio.emit('join_channel', {'channel_id': 1})

@sio.event
def connect_error(data):
    print(f"❌ [CLIENT] La connexion a échoué. Le serveur est-il lancé ? Erreur: {data}")

@sio.event
def disconnect():
    print("bw [CLIENT] Déconnecté du serveur.")

# Réception d'un message (correspond au .emit("new_message") de ton Rust)
@sio.on('new_message')
def on_new_message(data):
    print("\n📩 [CLIENT] MESSAGE REÇU DU SERVEUR !")
    print(f"   - Contenu : {data['content']}")
    print(f"   - ID Message : {data['id']}")
    print(f"   - Date : {data['created_at']}")
    print("-" * 30)

# Réception de l'info "quelqu'un écrit"
@sio.on('user_typing')
def on_user_typing(data):
    print(f"✍️  [CLIENT] Quelqu'un est en train d'écrire dans le channel {data}...")

# --- SCÉNARIO DE TEST ---

def main():
    try:
        # 2. Connexion au backend Rust (Port 3000 par défaut)
        print("⏳ [CLIENT] Tentative de connexion à http://localhost:3000...")
        sio.connect('http://localhost:3000')

        # On attend un peu pour laisser le temps au 'join_channel' de se faire
        time.sleep(1)

        # 3. Test : Envoyer un message
        print("\n➡ [CLIENT] Envoi du message 'send_message'...")
        payload = {
            'channel_id': 1,
            'content': 'Hello depuis Python ! 🐍'
        }
        sio.emit('send_message', payload)

        # 4. Test : Simuler le "Typing"
        print("➡ [CLIENT] Envoi du signal 'typing_start'...")
        sio.emit('typing_start', {'channel_id': 1})

        # On garde le script en vie pour écouter les réponses
        print("\n🎧 [CLIENT] En écoute... (CTRL+C pour quitter)")
        sio.wait()

    except Exception as e:
        print(f"❌ Erreur critique : {e}")

if __name__ == '__main__':
    main()