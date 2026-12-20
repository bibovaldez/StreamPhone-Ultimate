// Texts of the phone's dashboard. Key: Czech. Row: en, sk, de, pl, es, fr.
import { translator, type Table } from './i18n.svelte';

const table: Table = {
  // Waiting screen
  'Telefon není spárovaný': ['Phone is not paired', 'Telefón nie je spárovaný', 'Telefon ist nicht gekoppelt', 'Telefon nie jest sparowany', 'El teléfono no está emparejado', "Le téléphone n'est pas associé"],
  'Na počítači otevři editor StreamPhone, záložku Připojení, a naskenuj QR kód.': [
    'On the computer, open StreamPhone, go to Connection and scan the QR code.',
    'Na počítači otvor StreamPhone, záložku Pripojenie, a naskenuj QR kód.',
    'Öffne StreamPhone am Computer, wechsle zu Verbindung und scanne den QR-Code.',
    'Na komputerze otwórz StreamPhone, zakładkę Połączenie, i zeskanuj kod QR.',
    'En el ordenador, abre StreamPhone, ve a Conexión y escanea el código QR.',
    "Sur l'ordinateur, ouvrez StreamPhone, onglet Connexion, et scannez le code QR.",
  ],
  'Máš v telefonu aplikaci StreamPhone? Spáruj telefon v ní.': [
    'Is the StreamPhone app on this phone? Pair the phone there.',
    'Máš v telefóne aplikáciu StreamPhone? Spáruj telefón v nej.',
    'Ist die StreamPhone-App auf diesem Telefon? Kopple das Telefon dort.',
    'Masz w telefonie aplikację StreamPhone? Sparuj telefon w niej.',
    '¿Tienes la aplicación StreamPhone en el teléfono? Empareja el teléfono allí.',
    "L'application StreamPhone est sur ce téléphone ? Associez le téléphone depuis celle-ci.",
  ],
  'Potvrď připojení na počítači…': ['Confirm the connection on the computer…', 'Potvrď pripojenie na počítači…', 'Bestätige die Verbindung am Computer…', 'Potwierdź połączenie na komputerze…', 'Confirma la conexión en el ordenador…', "Confirmez la connexion sur l'ordinateur…"],
  'Na obrazovce počítače se objevila otázka. Klikni v ní na Ano.': [
    "A question has appeared on the computer's screen. Click Yes in it.",
    'Na obrazovke počítača sa objavila otázka. Klikni v nej na Áno.',
    'Auf dem Bildschirm des Computers ist eine Frage erschienen. Klicke dort auf Ja.',
    'Na ekranie komputera pojawiło się pytanie. Kliknij w nim Tak.',
    'En la pantalla del ordenador ha aparecido una pregunta. Haz clic en Sí.',
    "Une question est apparue sur l'écran de l'ordinateur. Cliquez sur Oui.",
  ],
  'Požádat počítač o povolení': ['Ask the computer to allow it', 'Požiadať počítač o povolenie', 'Computer um Erlaubnis bitten', 'Poproś komputer o zgodę', 'Pedir permiso al ordenador', "Demander l'autorisation à l'ordinateur"],
  'Na počítači bylo připojení odmítnuto.': ['The connection was refused on the computer.', 'Na počítači bolo pripojenie odmietnuté.', 'Die Verbindung wurde am Computer abgelehnt.', 'Połączenie zostało odrzucone na komputerze.', 'La conexión fue rechazada en el ordenador.', "La connexion a été refusée sur l'ordinateur."],
  'Počítač teď žádost nepřijal. Zkus to za minutu znovu.': ['The computer did not take the request just now. Try again in a minute.', 'Počítač teraz žiadosť neprijal. Skús to o minútu znova.', 'Der Computer hat die Anfrage gerade nicht angenommen. Versuche es in einer Minute erneut.', 'Komputer nie przyjął teraz prośby. Spróbuj ponownie za minutę.', 'El ordenador no aceptó la solicitud ahora. Inténtalo de nuevo en un minuto.', "L'ordinateur n'a pas pris la demande. Réessayez dans une minute."],
  'Nebo opiš kód': ['Or type the code', 'Alebo opíš kód', 'Oder Code eintippen', 'Albo wpisz kod', 'O escribe el código', 'Ou saisissez le code'],
  'Spárovat': ['Pair', 'Spárovať', 'Koppeln', 'Sparuj', 'Emparejar', 'Associer'],
  'Kód neplatí nebo už vypršel.': ['The code is wrong or has expired.', 'Kód neplatí alebo už vypršal.', 'Der Code ist falsch oder abgelaufen.', 'Kod jest błędny lub wygasł.', 'El código no es válido o ha caducado.', 'Le code est incorrect ou a expiré.'],
  'Otevřít v aplikaci': ['Open in the app', 'Otvoriť v aplikácii', 'In der App öffnen', 'Otwórz w aplikacji', 'Abrir en la aplicación', "Ouvrir dans l'application"],
  'Pokračovat v prohlížeči': ['Continue in the browser', 'Pokračovať v prehliadači', 'Im Browser fortfahren', 'Kontynuuj w przeglądarce', 'Continuar en el navegador', 'Continuer dans le navigateur'],
  'Čekám na počítač…': ['Waiting for the computer…', 'Čakám na počítač…', 'Warte auf den Computer…', 'Czekam na komputer…', 'Esperando al ordenador…', "En attente de l'ordinateur…"],
  'Neznámý widget': ['Unknown widget', 'Neznámy widget', 'Unbekanntes Widget', 'Nieznany widżet', 'Widget desconocido', 'Widget inconnu'],
  'Telefon s Androidem': ['Android phone', 'Telefón s Androidom', 'Android-Telefon', 'Telefon z Androidem', 'Teléfono Android', 'Téléphone Android'],
  'Prohlížeč': ['Browser', 'Prehliadač', 'Browser', 'Przeglądarka', 'Navegador', 'Navigateur'],

  // AI sessions
  'AI relace': ['AI sessions', 'AI relácie', 'KI-Sitzungen', 'Sesje AI', 'Sesiones de IA', 'Sessions IA'],
  'Připraveno': ['Ready', 'Pripravené', 'Bereit', 'Gotowe', 'Listo', 'Prêt'],
  'Pracuje': ['Working', 'Pracuje', 'Arbeitet', 'Pracuje', 'Trabajando', 'En cours'],
  'Čeká na tebe': ['Waiting for you', 'Čaká na teba', 'Wartet auf dich', 'Czeka na ciebie', 'Te espera', 'Vous attend'],
  'Hotovo': ['Done', 'Hotovo', 'Fertig', 'Gotowe', 'Hecho', 'Terminé'],
  'teď': ['now', 'teraz', 'jetzt', 'teraz', 'ahora', 'maintenant'],
  'Relace': ['Session', 'Relácia', 'Sitzung', 'Sesja', 'Sesión', 'Session'],
  'Zamítnout': ['Deny', 'Zamietnuť', 'Ablehnen', 'Odrzuć', 'Denegar', 'Refuser'],
  'Povolit': ['Allow', 'Povoliť', 'Erlauben', 'Zezwól', 'Permitir', 'Autoriser'],
  'Žádná relace neběží': ['No session is running', 'Žiadna relácia nebeží', 'Keine Sitzung aktiv', 'Żadna sesja nie działa', 'No hay sesiones activas', 'Aucune session en cours'],

  // Discord
  'Discord odmítl token bota': ['Discord turned the bot\'s token down', 'Discord odmietol token bota', 'Discord hat den Token des Bots abgelehnt', 'Discord odrzucił token bota', 'Discord rechazó el token del bot', 'Discord a refusé le jeton du bot'],
  'Bot potřebuje zapnuté intenty Presence a Server Members': ['The bot needs the Presence and Server Members intents switched on', 'Bot potrebuje zapnuté intenty Presence a Server Members', 'Der Bot braucht die Intents Presence und Server Members', 'Bot potrzebuje włączonych intencji Presence i Server Members', 'El bot necesita los intents Presence y Server Members activados', 'Le bot a besoin des intents Presence et Server Members'],
  'Bot zatím není na žádném serveru': ['The bot is not on any server yet', 'Bot zatiaľ nie je na žiadnom serveri', 'Der Bot ist noch auf keinem Server', 'Bot nie jest jeszcze na żadnym serwerze', 'El bot aún no está en ningún servidor', 'Le bot n\'est encore sur aucun serveur'],
  'Offline': ['Offline', 'Offline', 'Offline', 'Offline', 'Desconectado', 'Hors ligne'],
  'Server nemá zapnutý widget': ['The server has its widget turned off', 'Server nemá zapnutý widget', 'Das Server-Widget ist deaktiviert', 'Serwer ma wyłączony widżet', 'El servidor tiene el widget desactivado', 'Le widget du serveur est désactivé'],
  'Server s tímto ID neexistuje': ['No server has this ID', 'Server s týmto ID neexistuje', 'Kein Server mit dieser ID', 'Serwer o tym ID nie istnieje', 'No existe un servidor con este ID', 'Aucun serveur avec cet identifiant'],
  'Discord není dostupný': ['Discord is unreachable', 'Discord nie je dostupný', 'Discord ist nicht erreichbar', 'Discord jest niedostępny', 'Discord no está disponible', 'Discord est inaccessible'],
  'V editoru přidej ID serveru': ['Add a server ID in the editor', 'V editore pridaj ID servera', 'Füge im Editor eine Server-ID hinzu', 'Dodaj ID serwera w edytorze', 'Añade un ID de servidor en el editor', "Ajoutez un identifiant de serveur dans l'éditeur"],
  'Zjišťuji…': ['Checking…', 'Zisťujem…', 'Prüfe…', 'Sprawdzam…', 'Comprobando…', 'Vérification…'],
  'Nikdo z přátel není online': ['No friends are online', 'Nikto z priateľov nie je online', 'Keine Freunde online', 'Nikt ze znajomych nie jest online', 'Ningún amigo en línea', 'Aucun ami en ligne'],
  'Nikdo není online': ['Nobody is online', 'Nikto nie je online', 'Niemand ist online', 'Nikt nie jest online', 'Nadie en línea', 'Personne en ligne'],
  '{n} online': ['{n} online', '{n} online', '{n} online', '{n} online', '{n} en línea', '{n} en ligne'],

  // Media
  'Neznámá skladba': ['Unknown track', 'Neznáma skladba', 'Unbekannter Titel', 'Nieznany utwór', 'Pista desconocida', 'Titre inconnu'],
  'Nic nehraje': ['Nothing playing', 'Nič nehrá', 'Keine Wiedergabe', 'Nic nie gra', 'Nada en reproducción', 'Aucune lecture'],
  'Předchozí': ['Previous', 'Predchádzajúca', 'Zurück', 'Poprzedni', 'Anterior', 'Précédent'],
  'Přehrát / pauza': ['Play / pause', 'Prehrať / pauza', 'Wiedergabe / Pause', 'Odtwórz / pauza', 'Reproducir / pausa', 'Lecture / pause'],
  'Další': ['Next', 'Ďalšia', 'Weiter', 'Następny', 'Siguiente', 'Suivant'],
  'Ztlumit': ['Mute', 'Stlmiť', 'Stumm', 'Wycisz', 'Silenciar', 'Muet'],
  'Hlasitost': ['Volume', 'Hlasitosť', 'Lautstärke', 'Głośność', 'Volumen', 'Volume'],

  // Local models
  'Lokální modely': ['Local models', 'Lokálne modely', 'Lokale Modelle', 'Modele lokalne', 'Modelos locales', 'Modèles locaux'],
  'Neběží': ['Not running', 'Nebeží', 'Läuft nicht', 'Nie działa', 'Detenido', 'Arrêté'],
  '{n} v paměti': ['{n} loaded', '{n} v pamäti', '{n} geladen', '{n} w pamięci', '{n} en memoria', '{n} en mémoire'],
  'Nic v paměti': ['Nothing loaded', 'Nič v pamäti', 'Nichts geladen', 'Nic w pamięci', 'Nada en memoria', 'Rien en mémoire'],
  '{n} k dispozici': ['{n} available', '{n} k dispozícii', '{n} verfügbar', '{n} dostępnych', '{n} disponibles', '{n} disponibles'],
  '{n} na disku': ['{n} on disk', '{n} na disku', '{n} auf der Festplatte', '{n} na dysku', '{n} en disco', '{n} sur le disque'],
  'Žádný server neběží': ['No server is running', 'Žiadny server nebeží', 'Kein Server läuft', 'Żaden serwer nie działa', 'Ningún servidor activo', 'Aucun serveur actif'],

  // Processes, computer
  'Procesy': ['Processes', 'Procesy', 'Prozesse', 'Procesy', 'Procesos', 'Processus'],
  'Paměť': ['Memory', 'Pamäť', 'Speicher', 'Pamięć', 'Memoria', 'Mémoire'],
  'Ukončit': ['End', 'Ukončiť', 'Beenden', 'Zakończ', 'Finalizar', 'Arrêter'],
  'Načítám…': ['Loading…', 'Načítavam…', 'Lade…', 'Ładowanie…', 'Cargando…', 'Chargement…'],
  'Počítač': ['Computer', 'Počítač', 'Computer', 'Komputer', 'Ordenador', 'Ordinateur'],

  // Focus timer
  'Přestávka': ['Break', 'Prestávka', 'Pause', 'Przerwa', 'Descanso', 'Pause'],
  'Soustředění': ['Focus', 'Sústredenie', 'Fokus', 'Skupienie', 'Concentración', 'Concentration'],
  'Dokončená kola: {n}': ['Finished rounds: {n}', 'Dokončené kolá: {n}', 'Abgeschlossene Runden: {n}', 'Ukończone rundy: {n}', 'Rondas completadas: {n}', 'Cycles terminés : {n}'],
  'Od začátku': ['Start over', 'Od začiatku', 'Von vorn', 'Od początku', 'Reiniciar', 'Recommencer'],
  'Pozastavit': ['Pause', 'Pozastaviť', 'Pausieren', 'Wstrzymaj', 'Pausar', 'Mettre en pause'],
  'Spustit': ['Start', 'Spustiť', 'Starten', 'Start', 'Iniciar', 'Démarrer'],
  'Přeskočit': ['Skip', 'Preskočiť', 'Überspringen', 'Pomiń', 'Saltar', 'Passer'],

  // To-do list
  'Úkoly': ['Tasks', 'Úlohy', 'Aufgaben', 'Zadania', 'Tareas', 'Tâches'],
  'Vrátit': ['Undo', 'Vrátiť', 'Rückgängig', 'Cofnij', 'Deshacer', 'Annuler'],
  'Smazat': ['Delete', 'Zmazať', 'Löschen', 'Usuń', 'Eliminar', 'Supprimer'],
  'Nic na seznamu': ['Nothing on the list', 'Nič na zozname', 'Die Liste ist leer', 'Lista jest pusta', 'La lista está vacía', 'La liste est vide'],
  'Nový úkol': ['New task', 'Nová úloha', 'Neue Aufgabe', 'Nowe zadanie', 'Nueva tarea', 'Nouvelle tâche'],
  'Přidat': ['Add', 'Pridať', 'Hinzufügen', 'Dodaj', 'Añadir', 'Ajouter'],

  // Weather & Clock Status Strip
  'Počasí': ['Weather', 'Počasie', 'Wetter', 'Pogoda', 'Clima', 'Météo'],
  'Počasí nedostupné': ['Weather unavailable', 'Počasie nedostupné', 'Wetter nicht verfügbar', 'Pogoda niedostępna', 'Clima no disponible', 'Météo indisponible'],
  'Načítám počasí…': ['Loading weather…', 'Načítavam počasie…', 'Wetter wird geladen…', 'Ładowanie pogody…', 'Cargando el clima…', 'Chargement météo…'],
  'Pocitově {temp}°': ['Feels like {temp}°', 'Pocitovo {temp}°', 'Gefühlt {temp}°', 'Odczuwalna {temp}°', 'Sensación {temp}°', 'Ressenti {temp}°'],
  'čeká': ['waiting', 'čaká', 'wartet', 'oczekuje', 'en espera', 'en attente'],
  'nepřečteno': ['unread', 'neprečítané', 'ungelesen', 'nieprzeczytane', 'sin leer', 'non lus'],
  'Nedostupné': ['Unavailable', 'Nedostupné', 'Nicht verfügbar', 'Niedostępne', 'No disponible', 'Indisponible'],

  // Notifications
  'Oznámení': ['Notifications', 'Oznámenia', 'Benachrichtigungen', 'Powiadomienia', 'Notificaciones', 'Notifications'],
  'Vše': ['All', 'Všetko', 'Alle', 'Wszystkie', 'Todas', 'Toutes'],
  'Zprávy': ['Messaging', 'Správy', 'Nachrichten', 'Wiadomości', 'Mensajes', 'Messages'],
  'Označit vše jako přečtené': ['Mark all read', 'Označiť všetko ako prečítané', 'Alle gelesen', 'Oznacz wszystkie', 'Marcar todo leído', 'Tout marquer lu'],
  'Vymazat vše': ['Clear', 'Vymazať', 'Leeren', 'Wyczyść', 'Limpiar', 'Effacer'],
  'Žádná oznámení': ['No notifications yet', 'Zatiaľ žiadne oznámenia', 'Noch keine Benachrichtigungen', 'Brak powiadomień', 'Sin notificaciones', 'Aucune notification'],
  'Sledování oznámení není dostupné': ['Listener unavailable', 'Sledovanie oznámení nie je dostupné', 'Listener nicht verfügbar', 'Nasłuch niedostępny', 'Escucha no disponible', 'Écoute indisponible'],
  'Nerušit aktivní — zvuky jsou ztlumené': ['Do Not Disturb is active — chimes muted', 'Nerušiť je aktívne — zvuky sú stlmené', 'Bitte nicht stören aktiv — Töne stumm', 'Nie przeszkadzać — dźwięki wyciszone', 'No molestar activo — sonidos silenciados', 'Ne pas déranger actif — sons coupés'],
  'Ztlumit zvuky': ['Mute chimes', 'Stlmiť zvuky', 'Töne stumm', 'Wycisz dźwięki', 'Silenciar tonos', 'Couper les sons'],
  'Zvuky zapnuty': ['Chimes on', 'Zvuky zapnuté', 'Töne an', 'Dźwięki włączone', 'Tonos activados', 'Sons activés'],

  // Quick Controls
  'Rychlé ovládání': ['Quick Controls', 'Rýchle ovládanie', 'Schnellsteuerung', 'Szybkie sterowanie', 'Controles rápidos', 'Contrôles rapides'],
  'Wi-Fi': ['Wi-Fi', 'Wi-Fi', 'WLAN', 'Wi-Fi', 'Wi-Fi', 'Wi-Fi'],
  'Bluetooth': ['Bluetooth', 'Bluetooth', 'Bluetooth', 'Bluetooth', 'Bluetooth', 'Bluetooth'],
  'Nerušit': ['Do Not Disturb', 'Nerušiť', 'Nicht stören', 'Nie przeszkadzać', 'No molestar', 'Ne pas déranger'],
  'Zvuk': ['Audio Mute', 'Zvuk', 'Ton aus', 'Wycisz dźwięk', 'Silenciar audio', 'Muet audio'],
  'Mikrofon': ['Mic Mute', 'Mikrofón', 'Mikrofon', 'Mikrofon', 'Micrófono', 'Micro'],
  'Zamknout PC': ['Lock PC', 'Zamknúť PC', 'PC sperren', 'Zablokuj PC', 'Bloquear PC', 'Verrouiller PC'],
  'Uspat PC': ['Sleep PC', 'Uspať PC', 'PC Energiesparmodus', 'Uśpij PC', 'Suspender PC', 'Veille PC'],
  'Jas displeje': ['Brightness', 'Jas displeja', 'Helligkeit', 'Jasność', 'Brillo', 'Luminosité'],
  'Externí displej / N/A': ['External display / N/A', 'Externý displej / N/A', 'Externes Display / N/A', 'Zewnętrzny ekran / N/A', 'Pantalla externa / N/A', 'Écran externe / N/A'],
  'Opravdu uspat počítač?': ['Put PC to sleep?', 'Naozaj uspať počítač?', 'PC in den Energiesparmodus versetzen?', 'Uśpić komputer?', '¿Suspender el ordenador?', "Mettre l'ordinateur en veille ?"],
  'Uspat': ['Sleep', 'Uspať', 'Energiesparmodus', 'Uśpij', 'Suspender', 'Mettre en veille'],
  'Zrušit': ['Cancel', 'Zrušiť', 'Abbrechen', 'Anuluj', 'Cancelar', 'Annuler'],
  'Zapnuto': ['ON', 'ZAP', 'EIN', 'WŁ', 'ON', 'ON'],
  'Vypnuto': ['OFF', 'VYP', 'AUS', 'WYŁ', 'OFF', 'OFF'],
  'Ztlumeno': ['Muted', 'Stlmené', 'Stumm', 'Wyciszony', 'Silenciado', 'Muet'],
  'Aktivní': ['Active', 'Aktívne', 'Aktiv', 'Aktywny', 'Activo', 'Actif'],
};

export const t = translator(table);
export const keys = Object.keys(table);
