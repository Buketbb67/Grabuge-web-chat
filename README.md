# Grabuge

Une application de messagerie instantannée en ligne

## Description 
Notre application Grabuge inspirée de Discord permet de discuter avec d'autres utilisateurs via des channels 
repertoriés dans des serveurs. Les membres d'un serveur peuvent voir lorsque les autres sont connectés et 
lorsqu'ils écrivent des messages. Tous les utilisateurs ont également la possibilité de converser avec une IA. 

## Démarrer le container
docker compose up

## Lancer les tests unitaires
curl https://sh.rustup.rs -sSf | sh
cargo install cargo-tarpaulin@0.25.2
make coverage

## Lancer les tests 
make tests_run

## Accéder à la doc 
cd ./backend && cargo doc --no-deps

## Crédit
- Buket Bagci
- Corentin Frappier
- Santiago Vico
- Sevket Basak

![MySQL](https://img.shields.io/badge/mysql-4479A1.svg?style=for-the-badge&logo=mysql&logoColor=white)
![Next JS](https://img.shields.io/badge/Next-black?style=for-the-badge&logo=next.js&logoColor=white)
![Visual Studio Code](https://img.shields.io/badge/Visual%20Studio%20Code-0078d7.svg?style=for-the-badge&logo=visual-studio-code&logoColor=white)
![Rust](https://img.shields.io/badge/rust-%23000000.svg?style=for-the-badge&logo=rust&logoColor=white)
![TypeScript](https://img.shields.io/badge/typescript-%23007ACC.svg?style=for-the-badge&logo=typescript&logoColor=white)
![Arch](https://img.shields.io/badge/Arch%20Linux-1793D1?logo=arch-linux&logoColor=fff&style=for-the-badge)
