Documentation Grabuge Backend

Résumé du projet :

Il s’agit d’un projet étudiant dont le but est de développer une application de chat en ligne appelée Grabuge. Comme sur Discord, les utilisateurs peuvent se connecter à des serveurs et rejoindre des channels de discussion. Ils ont également la possibilité de converser avec une IA. 

Technologies : 
Le projet utilise en backend le langage Rust avec le framework Axum ainsi que Sqlx pour la base de données.

Configurations : 
	- Le fichier .env
A la base du projet, il faut créer un .env contenant les mêmes informations que dans le .env.example

	- le Cargo.toml
Voici les dépendances nécessaires à ce projet situés dans le Cargo.toml
Axum: Framework web pour gérer les routes et les requêtes HTTP.
Sqlx: Pour des requêtes SQL sécurisées et vérifiées à la compilation.
Serde: Pour transformer le JSON des requêtes en structures Rust.
Tokio: Le moteur asynchrone qui permet de gérer plusieurs utilisateurs en même temps.

	- le main.rs
Il permet de définir le router principal (Axum Router) qui regroupe toutes les routes du projet. 

Cycle de vie d'une requête : 

Client(front) > Route(main.rs) > Handler(src/handlers) > Service (src/services) > DB (src/db) > Base de données

Base de données : 

Le détail est à trouver dans le dossier database/init.sql
Voici l’architecture de la base de données qui est composée de 6 tables. 
- utilisateurs
- serveurs
- membres d’un serveur 
- channels 
- messages 
- liens d'invitation pour accéder à un serveur 

Logique du code : 

La logique du code est gérée par des fonctions services qui se situent dans le dossier src/services. Ces services sont répartis dans 6 fichiers auth, serveur, channel, invite, message, user. 

Une fonction service pour créer un serveur par exemple va vérifier que par exemple va vérifier que le nom du serveur n'est pas vide puis faire appel à la fonction db. Celles-ci permettent d'envoyer, récupérer, modifier et supprimer des données de la base de données. Ces fonctions se situent dans le dossier src/db. 

Enfin le handler fait le lien avec les routes. Les différents handlers situés dans le dossier src/handlers fait appelle aux services associés et vérifie que les requêtes http sont valides. 

Intégrer une nouvelle feature : 

1) vérifier qu'il existe une table correspondant à ce qu'on souhaite implémenter 
2) créer la fonction qui fait les requêtes sql nécessaires dans le bon fichier du dossier db
3) créer la fonction service puis lier à la ou les fonctions de l'étape 2 
4) créer le handler et appeler le service concerné
5) attribuer le handler à une route qui existe ou créer une nouvelle route 
6) tester 

Gestion des erreurs : 
Le fichier errors.rs à la racine du dossier backend permet de recenser les différents types d'erreurs. 

Comment tester : 
Dans un terminal tapez : 
- cd backend
- cargo sqlx prepare
(nb : Nous utilisons le mode "offline" de SQLx. Si vous modifiez une requête SQL, vous devez régénérer les métadonnées pour que le projet compile) 
- cd ..
- docker compose up --build 

// TO DO DOC WEB SOCKET SANTIAGO //




