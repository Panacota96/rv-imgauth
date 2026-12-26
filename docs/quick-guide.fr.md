> La version de référence est la version anglaise ([quick-guide.md](quick-guide.md)) ; cette traduction la suit.

# Guide rapide

RV ImgAuth cherche des signaux qu'une photo ou une image (JPEG, HEIC/HEIF, PNG, WebP) a été modifiée après la prise de
vue. Il lit chaque élément de preuve que vous lui donnez (un fichier, un dossier ou une liste de fichiers) sans le
modifier, en calcule l'empreinte et examine chaque image dans un processus d'analyse séparé : la structure du fichier,
les métadonnées (EXIF, XMP, IPTC, texte PNG), les tables de quantification JPEG et leurs empreintes, la double
compression, le copier-déplacer, la vignette incorporée et, en option, des images de référence connues. Il écrit aussi
des cartes visuelles (ELA, bruit, fantômes JPEG) pour l'expert. Il écrit des rapports pour l'expert et pour le client,
et inscrit chaque action dans un journal d'audit chaîné par empreintes. Ses constatations sont des **signaux, pas des
verdicts** : chacune dit ce qu'elle montre et ce qu'elle ne prouve pas. Une image sans constatation n'est pas prouvée
authentique, et une constatation ne prouve pas une manipulation et ne montre ni qui a modifié l'image, ni pourquoi.
Les cartes sont des aides visuelles, pas des résultats. Cette version ne décode pas les pixels HEIC. Cette page couvre
les six tâches courantes. Le guide complet est [usage.fr.md](usage.fr.md), et toutes les options sont dans
[usage-cli.md](usage-cli.md) (en anglais).

```mermaid
flowchart LR
    E[/"Images<br/>fichier, dossier ou liste"/] --> A["1 · analyze"]
    E --> AC["2 · analyze --case-dir"]
    A --> O[("rakvor-out/<br/>journaux + rapports + cartes")]
    AC --> C[("Dossier de l'affaire<br/>registre + journal de l'affaire + exécutions")]
    O --> VL["3 · verify-log"]
    C --> VC["4 · verify-case"]
    O -. "exécution hors ligne" .-> TS["5 · timestamp"]
    TS --> VL
    K[/"Photos prises par vous<br/>avec un appareil connu"/] --> FP["6 · fingerprints learn"]
    FP -. "base locale" .-> A
```

## Deux façons de l'utiliser

| Mode | Programme | Quand l'utiliser |
| --- | --- | --- |
| Application de bureau (GUI) | `rv-imgauth-gui.exe` (menu Démarrer : *RV ImgAuth*) | Windows 10/11. Vous choisissez les éléments et les options dans une seule fenêtre, appuyez sur **Lancer l'analyse**, puis regardez les cartes dans la visionneuse d'images. |
| Ligne de commande (CLI) | `rv-imgauth.exe` | Scripts, lots, commandes de vérification (`verify-log`, `verify-case`, `timestamp`) et base d'empreintes (`fingerprints`). |

Les deux utilisent le même moteur. Avec les mêmes éléments et les mêmes options, ils donnent les mêmes empreintes,
constatations et cartes, et écrivent les mêmes fichiers.

## Application de bureau : ce que fait chaque bouton

Rien n'est écrit sur le disque avant d'appuyer sur **Lancer l'analyse**. Chaque modification faite avant est gardée
en mémoire, puis inscrite dans le journal d'audit de l'exécution comme une entrée `ui_*` au démarrage de l'exécution.
Après l'exécution, les cartes que vous regardez dans la visionneuse d'images sont consignées dans le `review.jsonl` de
l'exécution (`ui_map_viewed`).

| Bouton ou case | Ce qu'il fait | Ce qu'il écrit |
| --- | --- | --- |
| **Ajouter des fichiers…** | Ouvre le sélecteur de fichiers de Windows et ajoute les fichiers choisis à la liste des éléments. | `ui_input_added` (une par fichier) |
| **Ajouter un dossier…** | Ajoute un dossier entier. | `ui_input_added` |
| **Ajouter le chemin** | Ajoute le chemin saisi dans la zone voisine (appuyer sur Entrée fait de même). | `ui_input_added` |
| Glisser-déposer | Les fichiers ou dossiers déposés sur la fenêtre sont ajoutés à la liste des éléments, comme avec **Ajouter des fichiers…**. | `ui_input_added` |
| **x** (à côté d'une entrée de la liste des éléments) | Retire cette entrée de la liste des éléments. | `ui_input_removed` |
| **Inclure les sous-dossiers** | Coché par défaut : les dossiers sont lus avec leurs sous-dossiers. | `ui_recursive_changed` |
| **Parcourir…** à côté de **Dossier de l'affaire** | Choisit le dossier partagé de l'affaire. Le dossier de sortie devient alors `<case>/runs/rv-imgauth/<RUN-ID>` et n'est plus modifiable. | `ui_case_dir_changed` |
| **Enregistrer d'abord les éléments de preuve avec RV HashInv** | Affiché dès qu'un dossier de l'affaire est défini. Exécute rv-hashinv sur les mêmes éléments avant l'analyse, pour que l'affaire ait son registre des preuves (Tâche 2). La ligne voisine affiche la version de rv-hashinv trouvée ou, en rouge, pourquoi aucune n'est utilisable. | `ui_intake_changed` |
| **Niveau d'erreur (ELA)**, **Bruit**, **Fantômes JPEG** (Cartes d'analyse) | Les cartes écrites pour chaque image. ELA et Bruit sont cochés par défaut ; Fantômes JPEG ne l'est pas. | `ui_maps_changed` |
| **Détection de copier-déplacer** | Coché par défaut. Cherche des zones copiées à l'intérieur de l'image. | `ui_copy_move_changed` |
| **Qualité JPEG pour l'ELA** et **Plus grande image** (sélecteurs) | La qualité de recompression de la carte ELA (95) et la plus grande image décodée (100 Mpx). | `ui_ela_quality_changed`, `ui_max_pixels_changed` |
| **Limites du processus d'analyse** (sélecteurs de délai et de mémoire) | Temps (120 s) et mémoire (2048 Mo) accordés au processus d'analyse pour une image. Au-delà, l'image reçoit `PARSER_FAILED` et l'analyse continue. | `ui_worker_timeout_changed`, `ui_worker_memory_changed` |
| **Tous les fichiers** / **Fichiers signalés uniquement** (Rapports par fichier) | Rapports par fichier pour tous les fichiers, ou seulement pour ceux qui ont une constatation au-dessus d'informative. | `ui_item_reports_changed` |
| **Ajouter une référence** et **Parcourir…** à côté de **Images de référence** | Ajoutent des originaux connus de l'appareil allégué (chemins saisis, séparés par `;`, ou fichiers choisis). Chacun est listé avec un **x** qui le retire. | `ui_references_changed` |
| **Parcourir…** à côté de **Base d'empreintes supplémentaire** | Choisit une base d'empreintes supplémentaire (`.json`, telle qu'écrite par `fingerprints export`). ImgAuth ignore les bases illisibles ou invalides. | `ui_fingerprints_db_changed` |
| **Parcourir…** à côté de **Dossier de sortie** | Choisit où sont écrits `logs/` et `reports/` (par défaut `rakvor-out`). | Rien jusqu'à l'exécution : le dossier utilisé est consigné dans `environment.json` |
| **Expert** et **Référence du dossier** (champs de texte) | Le nom de l'expert (par défaut : votre utilisateur Windows) et une référence d'affaire facultative. | Rien jusqu'à l'exécution : l'expert est écrit dans chaque entrée d'audit et chaque rapport, la référence sur les rapports |
| **Horodatage de confiance** (case et adresse) | Coché par défaut. Demande à l'autorité RFC 3161 de cette adresse d'horodater le journal d'audit. Si l'enregistrement est activé, RV HashInv envoie une demande distincte avant l'analyse. | `ui_timestamp_changed` |
| **Parcourir…** à côté de **Certificat de signature (.p12/.pfx)** | Choisit votre certificat. Chaque rapport PDF est alors signé avec lui. Saisissez le **Mot de passe du certificat** dans le champ en dessous. Le mot de passe est gardé en mémoire seulement et n'est jamais journalisé. | `ui_signing_certificate_changed` (le chemin seulement) |
| **Lancer l'analyse** | Lance l'exécution avec les réglages affichés. | `ui_start_clicked`, puis toute l'exécution (voir [Où vont les sorties](#où-vont-les-sorties)) |
| **Annuler** | S'arrête après le fichier en cours de lecture et écrit des rapports partiels. | `item_cancelled`, `run_cancelled` |
| **Ouvrir le rapport** | Ouvre le rapport de statistiques (`statistics.<LANG>.html`) de l'exécution terminée. | Rien |
| **Ouvrir le dossier des journaux** | Ouvre le dossier des journaux de l'exécution. | Rien |
| **Ouvrir le rapport d'empreintes** | Après une exécution avec **Enregistrer d'abord les éléments de preuve avec RV HashInv** : ouvre le rapport de statistiques de rv-hashinv. | Rien |
| **Voir l'image** (un par ligne du tableau Résultats) | Ouvre la visionneuse d'images sur cet élément : l'aperçu de l'original et une carte côte à côte ou superposés, les constatations, la structure du fichier et les métadonnées. | `ui_map_viewed` dans le `review.jsonl` de l'exécution, une fois par élément, carte et mode d'affichage montrés |
| **Retour aux résultats** | Quitte la visionneuse d'images. | Rien |
| **-**, **+** et **Ajuster** (visionneuse d'images) | Dézooment, zooment et réinitialisent le zoom partagé de l'original et de la superposition. La molette zoome aussi et le glisser déplace. | Rien |
| **ID des éléments** (panneau de résultat) | Après une exécution dans un dossier de l'affaire, liste l'identifiant de chaque élément (E0001…) et son contrôle contre le registre. Lecture seule. | Rien |
| **Avertissements** (panneau de résultat) | Liste les erreurs rencontrées pendant l'exécution. Lecture seule. | Rien ici : l'exécution journalise chaque erreur comme `item_error` |

L’analyse des dossiers ignore les liens symboliques, les jonctions et les fichiers spéciaux. L’avertissement et le rapport statistique indiquent le total. L’application affiche jusqu’à trois exemples et `audit.jsonl` consigne chaque entrée ignorée. Si le traitement s’arrête de manière inattendue, l’application signale un échec et le dossier d’exécution reste incomplet.

Cet horodatage n'est qualifié au sens d'eIDAS que si l'adresse est celle d'un prestataire de
services de confiance qualifié (QTSP) inscrit sur une liste de confiance de l'UE ; l'adresse par défaut (DigiCert) ne
l'est pas.

Les sélecteurs (algorithmes d'empreinte, langue des rapports, langue de l'interface, fiche de traçabilité) sont aussi
consignés : `ui_hash_selection_changed`, `ui_language_changed`, `ui_interface_language_changed` et
`ui_jurisdiction_changed`. Dans la visionneuse d'images, les sélecteurs **Fichier** et **Superposition**, l'affichage
**Côte à côte** / **Superposé** et le curseur **Opacité de la carte** choisissent ce qui est montré ; avant d'afficher
une image, la visionneuse la compare à l'empreinte du journal d'audit (vert : correspond ; rouge : modifiée après
l'exécution).

**Mode d'emploi** ouvre l'aide. Sélectionnez **Fermer** ou appuyez sur Échap pour revenir au formulaire. Sélectionnez **Ouvrir le guide** pour ouvrir le guide rapide installé.

<!-- help:begin (generated from i18n help data: do not edit by hand) -->

### Analyse des images

Examinez la structure, les métadonnées et les indices de compression. Utilisez les constats pour orienter l'examen. Une carte ou un constat n'établit pas une manipulation, et un résultat sans constat n'établit pas l'authenticité.

1. Ajoutez des images ou des dossiers, ou utilisez les chemins enregistrés dans l'affaire.
2. Choisissez les empreintes, cartes et limites. Ajoutez des références connues si possible.
3. Vérifiez la sortie et les options de confiance. Cliquez sur Lancer l'analyse.
4. Examinez les résultats avec Voir l'image.

| Champ (tel qu'affiché) | Ce qu'il signifie | Obligatoire ? | Quoi saisir | Invalide si |
| --- | --- | --- | --- | --- |
| **Langue de l'interface** | Change la langue de la fenêtre et de l'aide, indépendamment de celle des rapports. | Facultatif (par défaut : English) | Choisissez English, Español ou Français. | - |
| **1. Éléments de preuve** | Fichiers et dossiers à analyser. Si un dossier d'affaire est renseigné et que la liste est vide, l'application utilise les chemins du registre. | Obligatoire | Ajoutez des fichiers ou des dossiers à la liste, ou renseignez un dossier d'affaire. | L'enregistrement avec RV HashInv exige toujours une liste explicite. Sans dossier d'affaire, une liste vide désactive Lancer l'analyse. Si le registre de l'affaire est vide, ajoutez au moins un élément. Un chemin inaccessible ou non pris en charge provoque une erreur à la collecte des entrées. |
| **Ajouter des fichiers…** | Ajoute les fichiers sélectionnés à la liste des éléments. | Bouton | Sous Windows, choisissez un ou plusieurs fichiers dans le sélecteur. | - |
| **Ajouter un dossier…** | Ajoute le dossier sélectionné à la liste des éléments. | Bouton | Sous Windows, choisissez un dossier dans le sélecteur. | - |
| **…ou saisissez / collez un chemin puis Entrée** | Permet de saisir ou de coller le chemin d'un fichier ou d'un dossier. | Facultatif (par défaut : Vide) | Saisissez un chemin, puis appuyez sur Entrée ou cliquez sur Ajouter le chemin. | - |
| **Ajouter le chemin** | Ajoute le chemin saisi à la liste des éléments. | Bouton | Cliquez après avoir saisi un chemin. Si le champ est vide, le bouton est sans effet. | - |
| **x** | Retire une entrée de la liste sans supprimer le fichier ni le dossier. | Bouton | Cliquez sur le x à côté de l'entrée. | - |
| **Inclure les sous-dossiers** | Inclut les sous-dossiers lors de la collecte des fichiers dans un dossier d'entrée. | Facultatif (par défaut : Cochée) | Cochez la case pour inclure les sous-dossiers. Décochez-la pour vous limiter aux fichiers du premier niveau. | - |
| **Dossier de l'affaire** | Fixe la sortie dans l'affaire. RV Hub peut fournir le dossier. Les fichiers dont le hachage a réussi sont comparés aux entrées correspondantes du registre si elles existent. | Facultatif (par défaut : Vide) | Saisissez un chemin et quittez le champ pour l'appliquer, ou utilisez Parcourir sous Windows. Pour une nouvelle affaire, renseignez aussi Référence du dossier. | Une nouvelle affaire exige un identifiant. À l'ouverture d'une affaire existante, l'application vérifie case-log.jsonl et evidence/registry.json. Elle ignore evidence/registry.csv et les journaux des exécutions précédentes. L'exécution s'arrête si la vérification échoue ou si l'identifiant ne correspond pas. |
| **Parcourir…** | Ouvre le sélecteur du dossier d'affaire. | Bouton | Sous Windows, sélectionnez un dossier. | - |
| **Enregistrer d'abord les éléments de preuve avec RV HashInv** | Lance RV HashInv en premier pour enregistrer les éléments dans l'affaire. | Facultatif (par défaut : Décochée) | Indiquez un dossier d'affaire et ajoutez des fichiers ou dossiers. | Des entrées explicites et un rv-hashinv fonctionnel sont requis. Une annulation ou un code de sortie autre que 0 ou 3 bloque l'analyse. Avec 0 ou 3, l'analyse peut aboutir malgré des erreurs d'enregistrement. Vérifiez le rapport de RV HashInv et les identifiants des éléments de preuve. |
| **2. Algorithmes d'empreinte (1 ou 2)** | Définit les empreintes à calculer pour chaque fichier. Dans une affaire, l'application peut ajouter ou remplacer un algorithme pour comparer les empreintes avec celles du registre. | Obligatoire | Sélectionnez un ou deux algorithmes. La case sha256 est cochée au démarrage. | La dernière case cochée ne peut pas être décochée. Lorsque deux cases sont cochées, les autres sont désactivées. |
| **md5** | Calcule l'empreinte md5 de chaque fichier. | Facultatif (par défaut : Décochée) | Cochez ou décochez la case dans la limite d'un ou deux algorithmes. | - |
| **sha1** | Calcule l'empreinte sha1 de chaque fichier. | Facultatif (par défaut : Décochée) | Cochez ou décochez la case dans la limite d'un ou deux algorithmes. | - |
| **sha256** | Calcule l'empreinte sha256 de chaque fichier. | Facultatif (par défaut : Cochée) | Cochez ou décochez la case dans la limite d'un ou deux algorithmes. | - |
| **sha512** | Calcule l'empreinte sha512 de chaque fichier. | Facultatif (par défaut : Décochée) | Cochez ou décochez la case dans la limite d'un ou deux algorithmes. | - |
| **sha3-256** | Calcule l'empreinte sha3-256 de chaque fichier. | Facultatif (par défaut : Décochée) | Cochez ou décochez la case dans la limite d'un ou deux algorithmes. | - |
| **blake3** | Calcule l'empreinte blake3 de chaque fichier. | Facultatif (par défaut : Décochée) | Cochez ou décochez la case dans la limite d'un ou deux algorithmes. | - |
| **Niveau d'erreur (ELA)** | Montre les différences de recompression des images JPEG décodées. | Facultatif (par défaut : Cochée) | Cochez pour activer ou décochez pour ignorer. | - |
| **Bruit** | Montre le bruit résiduel et les niveaux de bruit des pixels décodés. | Facultatif (par défaut : Cochée) | Cochez pour activer ou décochez pour ignorer. | - |
| **Fantômes JPEG** | Compare les recompressions JPEG de qualité 50, 60, 70, 80 et 90 sur les JPEG décodés de 24 MP au maximum. | Facultatif (par défaut : Décochée) | Cochez pour activer ou décochez pour ignorer. | - |
| **Détection de copier-déplacer** | Recherche des zones similaires dans l'image décodée. | Facultatif (par défaut : Cochée) | Cochez pour activer ou décochez pour ignorer. | - |
| **Qualité JPEG pour l'ELA** | Règle la qualité de recompression JPEG pour ELA uniquement. | Facultatif (par défaut : 95) | 75, 85, 90, 95, 100 | - |
| **Plus grande image** | Ignore l'analyse des pixels au-delà de cette taille. La structure et les métadonnées restent analysables. | Facultatif (par défaut : 100 Mpx) | 25, 50, 100, 120 Mpx | - |
| **Délai max. (s)** | Limite la durée du processus par image. Un dépassement produit PARSER_FAILED. | Facultatif (par défaut : 120 s) | 60, 120, 300, 600, 1800 s | - |
| **Mémoire (Mo)** | Fixe la limite de mémoire du processus de traitement des images. | Facultatif (par défaut : 2048 MB) | 1024, 2048, 4096, 8192, 16384 MB | - |
| **Tous les fichiers** | Demande des rapports pour chaque élément traité. | Facultatif (par défaut : Cochée) | Sélectionnez cette option. | - |
| **Fichiers signalés uniquement** | Omet les rapports individuels de statut ok. Les statistiques incluent ces éléments. | Facultatif (par défaut : Décochée) | Sélectionnez cette option. | - |
| **Images de référence** | Compare les images analysées aux références dont la lecture et l'analyse ont réussi. La propriété doit être applicable à cet élément et identique dans toutes les références analysées. | Facultatif (par défaut : Vide) | Séparez les chemins par ; et appuyez sur Entrée. Utilisez des originaux connus du même appareil. | Chaque chemin ajouté doit désigner un fichier. |
| **Ajouter une référence** | Ajoute les références saisies à la liste. | Bouton | Cliquez après avoir saisi les chemins. | - |
| **Parcourir…** | Sélectionne les images de référence sous Windows. | Bouton | jpg, jpeg, png, webp, heic, heif | - |
| **x** | Retire une référence de la liste uniquement. | Bouton | Cliquez sur x à côté de la référence. | - |
| **Base d'empreintes supplémentaire** | Sélectionne une base d'empreintes supplémentaire pour cette analyse. | Facultatif (par défaut : Vide) | Saisissez le chemin du fichier JSON des empreintes et quittez le champ. | Un fichier absent bloque le lancement. ImgAuth ignore les bases illisibles ou invalides. Dans audit.jsonl, vérifiez que la source extra de fingerprint_dbs a le statut loaded. |
| **Parcourir…** | Sélectionne la base supplémentaire d'empreintes sous Windows. | Bouton | Sélectionnez un fichier JSON. | - |
| **Langue des rapports** | Détermine les langues des statistiques, des analyses techniques et des synthèses. La fiche de chaîne de conservation suit la juridiction. | Facultatif (par défaut : English) | Choisissez English, Español, Français ou Les trois (EN + ES + FR). | - |
| **Dossier de sortie** | Indique où écrire les journaux et les rapports. Si un dossier d'affaire est renseigné, l'application remplit et verrouille ce champ. | Obligatoire | Sans affaire, saisissez ou sélectionnez un dossier accessible en écriture. La valeur initiale est rakvor-out. | Sans dossier d'affaire, un chemin vide désactive Lancer l'analyse. L'exécution échoue si le dossier n'est pas accessible en écriture. |
| **Parcourir…** | Ouvre le sélecteur du dossier de sortie pour une exécution hors affaire. | Bouton | Sous Windows, sélectionnez un dossier. Le bouton est masqué lorsqu'un dossier d'affaire est renseigné. | - |
| **Expert** | Identifie l'expert dans le journal d'audit et les rapports. | Facultatif (par défaut : Nom d'utilisateur du système) | Saisissez un nom. Si le champ est vide, l'application reprend le nom d'utilisateur du système. | - |
| **Référence du dossier** | Ajoute la référence de l'affaire aux rapports. Pour une nouvelle affaire, elle est enregistrée dans case.json. | Facultatif (par défaut : Vide (nécessaire uniquement pour créer une affaire)) | Saisissez un identifiant pour créer une affaire. Une affaire existante fournit son identifiant enregistré et refuse un identifiant différent. | Une nouvelle affaire est refusée sans identifiant. Une affaire existante est refusée si l'identifiant saisi diffère de celui enregistré. |
| **Fiche de possession** | Sélectionne la fiche de chaîne de conservation. Pour la Colombie, elle est produite en espagnol et en anglais. Pour la France, elle est produite en français et en anglais. Une affaire existante utilise sa juridiction enregistrée. | Facultatif (par défaut : Colombie (Fiscalía)) | Choisissez Colombie (Fiscalía) ou France (scellé). | - |
| **Horodatage de confiance** | ImgAuth demande un horodatage RFC 3161 de la dernière empreinte de la chaîne d'audit entre les rapports individuels et le rapport statistique. Si l'enregistrement est activé, RV HashInv envoie une demande distincte avant l'analyse. | Facultatif (par défaut : Cochée) | Cochez la case pour demander l'horodatage. Décochez-la pour omettre la requête. La désactivation évite uniquement les demandes d'horodatage. Définissez RV_NO_UPDATE_CHECK=1 avant le lancement pour éviter la recherche de mises à jour. | - |
| **Adresse de la TSA** | Indique l'adresse à laquelle envoyer la requête d'horodatage. En cas d'échec de la requête, l'horodatage reste en attente et l'exécution peut se poursuivre. | Facultatif (par défaut : http://timestamp.digicert.com) | Saisissez l'adresse HTTP ou HTTPS d'une autorité d'horodatage. Une adresse vide ou un schéma non pris en charge laisse l'horodatage en attente. Le champ est modifiable si l'horodatage est activé. | - |
| **Certificat de signature (.p12/.pfx)** | Signe les PDF avec un fichier PKCS#12 contenant une clé privée RSA. | Facultatif (par défaut : Vide (PDF non signés)) | Saisissez le chemin du fichier ou utilisez Parcourir sous Windows. L'application refuse un chemin qui ne mène pas à un fichier. | L'exécution échoue avant l'analyse des images si le fichier ne peut pas être ouvert, si la clé n'est pas de type RSA ou si le mot de passe est incorrect. |
| **Parcourir…** | Ouvre le sélecteur du fichier de signature PKCS#12. | Bouton | Sous Windows, sélectionnez un fichier .p12 ou .pfx contenant une clé privée RSA. | - |
| **Mot de passe du certificat** | Permet d'ouvrir le fichier PKCS#12. Le mot de passe reste en mémoire et ne figure jamais dans les journaux. | Facultatif (par défaut : Vide) | Saisissez le mot de passe du fichier s'il en a un. | Un mot de passe incorrect arrête l'exécution avant l'analyse des images. |
| **Lancer l'analyse** | Au lancement de l'analyse, l'application copie la liste des éléments de preuve et les paramètres. Les commandes sont désactivées pendant l'exécution. Pendant l’analyse, l’application ignore les fichiers déposés sur la fenêtre et affiche un avis. La liste des éléments de preuve reste inchangée. | Bouton | Cliquez après avoir renseigné un dossier d'affaire ou ajouté au moins un élément et renseigné un dossier de sortie. D'autres contrôles ont lieu après le clic. | - |
| **Annuler** | Pendant l'enregistrement, demande un arrêt sans analyse. Ensuite, la demande est contrôlée entre les fichiers et les blocs de hachage. L'analyse en cours se termine avant l'arrêt. Les rapports partiels dépendent du succès de l'écriture. | Bouton | Cliquez pendant l'exécution. | - |
| **ID des éléments** | Affiche, pour chaque fichier rattaché à l'affaire, son identifiant d'élément et le résultat de la comparaison avec le registre : vérifié, non concordant ou absent du registre de l'affaire. | Facultatif (par défaut : Dépliée) | Cliquez sur le titre pour déplier ou replier la liste lorsque les résultats de l'affaire sont disponibles. | - |
| **Ouvrir le rapport** | Ouvre le rapport statistique HTML dans la langue de rapport sélectionnée (en anglais si les trois sont sélectionnées). | Bouton | Cliquez lorsque les résultats d'une exécution terminée ou annulée sont affichés. | - |
| **Ouvrir le dossier des journaux** | Ouvre le dossier des journaux de l'exécution. | Bouton | Cliquez lorsque les résultats d'une exécution terminée ou annulée sont affichés. | - |
| **Ouvrir le rapport d'empreintes** | Ouvre les statistiques d'enregistrement ou leur dossier si le HTML manque. | Bouton | Cliquez si le dossier du rapport d'enregistrement est disponible. | - |
| **Voir l'image** | Ouvre la visionneuse pour cette ligne. | Bouton | Cliquez sur une ligne disponible dans la visionneuse. | - |
| **Avertissements** | Liste les avertissements, dont les échecs d'horodatage d'ImgAuth. Vérifiez l'horodatage de l'enregistrement dans le rapport de RV HashInv. | Facultatif (par défaut : Dépliée) | Cliquez sur le titre pour replier ou déplier la liste lorsque des avertissements sont présents. | - |

Ce qu'il écrit et affiche:

- Sans affaire, &lt;OUT&gt;/logs/&lt;RUN-ID&gt;/ contient audit.jsonl, audit.log, hashes.csv et environment.json. &lt;OUT&gt;/reports/&lt;RUN-ID&gt;/ contient statistics.json et statistics.&lt;LANG&gt;.html et statistics.&lt;LANG&gt;.pdf. Chaque élément retenu pour les rapports a un sous-dossier items/&lt;INDEX&gt;-&lt;FILENAME&gt;/ contenant technical.json, summary.json, custody.json et les fichiers .&lt;LANG&gt;.html et .&lt;LANG&gt;.pdf correspondants. Les statistiques, les analyses techniques et les synthèses utilisent les langues de rapport sélectionnées. Les fiches de chaîne de conservation utilisent les langues de la juridiction.
- Pour les images analysées, les dossiers individuels peuvent contenir structure.json, metadata.json et, pour les pixels décodés, maps/original.png et les cartes applicables : ela.png, noise.png, noise-sigma.png, ghost-qNN.png, copymove.png, thumbnail-diff.png. audit.jsonl consigne les empreintes de environment.json, hashes.csv, des rapports individuels et statistiques générés et des sorties JSON et PNG des images dont le hachage a réussi. La copie lisible audit.log n'est pas vérifiée.
- Avec une affaire, ces fichiers sont écrits dans logs/ et reports/ sous &lt;CASE&gt;/runs/rv-imgauth/&lt;RUN-ID&gt;/. L'exécution ajoute run_started et run_finished à case-log.jsonl. La création d'une affaire écrit case.json. Seul RV HashInv écrit evidence/registry.json et evidence/registry.csv lors de l'enregistrement. À l'ouverture d'une affaire, l'application vérifie case-log.jsonl et evidence/registry.json. Utilisez verify-case pour vérifier les exécutions précédentes inscrites au journal de l'affaire. Cette commande vérifie audit.jsonl, les liens avec l'affaire, les horodatages et les sorties enregistrés, ainsi que review.jsonl s'il existe. Aucune des deux vérifications ne couvre evidence/registry.csv.
- Si l'horodatage RFC 3161 aboutit, timestamp-&lt;SEQ&gt;.tsr et timestamp-&lt;SEQ&gt;.json sont écrits dans le dossier des journaux. Le numéro de séquence est complété par des zéros pour atteindre au moins cinq chiffres. Si la demande d'ImgAuth échoue, l'application indique que l'horodatage est en attente et affiche un avertissement. Vérifiez l'horodatage de l'enregistrement dans le rapport de RV HashInv.
- La fenêtre indique la progression, les temps de traitement, le nombre de fichiers et d'erreurs, les constats par gravité, les résultats par fichier, les identifiants des éléments de l'affaire s'ils sont disponibles, et les avertissements. Les actions liées à l'aide rejoignent les autres actions de l'interface dans le préambule du journal d'audit de la prochaine exécution.
- Lancez verify-log séparément. Un contrôle réussi indique que la vérification n'a trouvé aucune entrée modifiée, supprimée ou réordonnée. Détecter une troncature ou une réécriture complète exige un point d'ancrage externe.

### Visionneuse d'images

Comparez l'aperçu enregistré aux cartes sans rouvrir l'élément de preuve. Les zones claires ou irrégulières peuvent venir du contenu de l'image, de la compression ou d'un redimensionnement, et ne démontrent pas à elles seules une retouche.

1. Sélectionnez un élément et une carte disponible. Consultez les indicateurs si des empreintes sont enregistrées.
2. Choisissez une vue. Zoomez avec la molette et faites glisser pour déplacer. Les cartes sont adaptées à l'aperçu.
3. Consultez les constats avec la structure et les métadonnées.

| Champ (tel qu'affiché) | Ce qu'il signifie | Obligatoire ? | Quoi saisir | Invalide si |
| --- | --- | --- | --- | --- |
| **Langue de l'interface** | Change la langue de la fenêtre et de l'aide, indépendamment de celle des rapports. | Facultatif (par défaut : English) | Choisissez English, Español ou Français. | - |
| **Retour aux résultats** | Revient au tableau des résultats. | Bouton | Cliquez pour fermer la visionneuse. | - |
| **Fichier** | Change d'image et réinitialise carte, zoom, déplacement et filtre. | Facultatif (par défaut : Ligne sélectionnée) | Choisissez un nom de fichier. | - |
| **Superposition** | Change de carte en conservant la zone visible. | Facultatif (par défaut : Première carte disponible) | Choisissez une carte produite pour cet élément. | Désactivé sans carte. |
| **Côte à côte** | Affiche aperçu et carte côte à côte. | Facultatif (par défaut : Cochée) | Sélectionnez cette option. | - |
| **Superposé** | Superpose la carte à l'aperçu. | Facultatif (par défaut : Décochée) | Sélectionnez cette option. | - |
| **Opacité de la carte** | Règle la visibilité de la carte en superposition. | Facultatif (par défaut : 0.50) | Faites glisser de 0 à 1. | - |
| ** - ** | Réduit le zoom jusqu'à 50 %. | Bouton | Cliquez une fois par cran. | - |
| ** + ** | Augmente le zoom jusqu'à 1600 %. | Bouton | Cliquez une fois par cran. | - |
| **Ajuster** | Rétablit le zoom à 100 % et recentre la vue. | Bouton | Cliquez après un zoom ou un déplacement. | - |
| **Constats pour ce fichier** | Présente les observations et leurs limites. | Facultatif (par défaut : Développé) | Cliquez sur le titre pour développer ou réduire. | - |
| **Structure du fichier** | Affiche les éléments, positions et longueurs disponibles. | Facultatif (par défaut : Réduit) | Cliquez sur le titre pour développer ou réduire. | - |
| **Métadonnées** | Affiche les balises disponibles et les problèmes de lecture. | Facultatif (par défaut : Développé) | Cliquez sur le titre pour développer ou réduire. | - |
| **Filtrer les balises…** | Filtre les lignes de métadonnées sans distinction de casse. | Facultatif (par défaut : Vide) | Saisissez une partie du groupe, de la balise ou de la valeur après chargement des métadonnées. | - |

Ce qu'il écrit et affiche:

- La visionneuse consigne ui_map_viewed dans review.jsonl à côté du fichier audit.jsonl lorsqu’une carte apparaît ou que l’élément, la carte ou le mode change. Tant que la même vue reste affichée, aucune entrée ne s’ajoute. Un élément sans carte ne crée aucune entrée. Si vous revenez ensuite à la même carte dans le même mode, la visionneuse enregistre une nouvelle vue. Si l'écriture échoue, l'événement est mis en attente pour le journal d'audit de la prochaine exécution.

Les éléments de preuve ne sont jamais modifiés : les outils Rakvor les lisent seulement. Chaque résultat est un signal, pas un verdict : il dit ce qui a été observé, pas ce que cela prouve.
<!-- help:end -->

## Tâche 1 : Analyser une image ou un dossier

1. Vérifiez une fois la version installée sur ce PC : `rv-imgauth self-test` doit afficher `PASS` pour chaque
   algorithme (code de sortie 0).
2. Lancez l'analyse sur une copie vérifiée des éléments (les fichiers natifs, pas des captures d'écran ni des copies
   réenregistrées), jamais sur le support d'origine. Omettez `--no-timestamp` quand le PC peut joindre la TSA :
   l'exécution obtient alors aussi l'horodatage (`timestamp: ok …`).

   ```powershell
   rv-imgauth analyze -i evidence -r --hash sha256,md5 --lang es --case CASE-2026-014 --actor "Ana Ruiz" --no-timestamp
   ```

3. Lisez le résumé. Sur une copie des éléments d'exemple (`examples\sample\evidence`, 15 images synthétiques) dans
   `evidence`, hors ligne (`--no-timestamp`), la commande ci-dessus affiche (le temps écoulé varie) :

   ```text
   DONE (high-severity findings)  run 20261126T132030Z-ab84ac
     items: 15  bytes: 1330737  errors: 0  elapsed: 2 min 33 s
     findings: high 1, medium 10, low 11, info 45
     timestamp: off
     report: rakvor-out\reports\20261126T132030Z-ab84ac\statistics.es.html
     logs:   rakvor-out\logs\20261126T132030Z-ab84ac
   ```

4. Ouvrez le fichier `report:`. Puis, pour chaque élément, ouvrez `technical.<LANG>.html` (pour l'expert) ou
   `summary.<LANG>.html` (pour le client), et regardez les cartes avec **Voir l'image** dans l'application de bureau
   (ou dans `maps/`, mais cette consultation n'est pas consignée).

**Ce qu'elle écrit :** `rakvor-out/logs/<RUN-ID>/` (journal d'audit, `hashes.csv`, `environment.json`) et
`rakvor-out/reports/<RUN-ID>/` (rapport de statistiques et, par élément, un examen technique, une synthèse, une fiche
de traçabilité, `structure.json`, `metadata.json` et `maps/`).

**Comment lire le résultat :** `DONE` avec le code de sortie 0 signifie aucune constatation de gravité élevée.
`DONE (high-severity findings)` avec le code de sortie 3 est un résultat normal pour des éléments de preuve, pas une
erreur : ici, l'exemple `pix-copy-move.jpg` donne `COPY_MOVE_CANDIDATE` à dessein. Ouvrez les éléments dont l'état est
`problem`. Chaque constatation indique ce qu'elle montre et ce qu'elle ne prouve pas ;
[usage.fr.md](usage.fr.md#5-interpréter-chaque-constatation) dit quoi vérifier avant de s'appuyer sur chaque code.
`timestamp: pending` signifie que l'autorité n'a pas pu être jointe (voir la Tâche 5).

Options de l'analyse :

| Option | Ce qu'elle règle |
| --- | --- |
| `--input` (`-i`) | Un fichier ou un dossier à examiner. Répétez-la pour plusieurs. |
| `--input-list` (`-L`) | Un fichier texte avec un chemin par ligne. |
| `--recursive` (`-r`) | Lire aussi les sous-dossiers. |
| `--hash` (`-H`) | Un ou deux parmi md5, sha1, sha256, sha512, sha3-256, blake3 (par défaut sha256). |
| `--out` (`-o`) | Dossier de sortie (par défaut `rakvor-out`). |
| `--lang` (`-l`) | Langue des rapports : en, es, fr ou all. |
| `--actor` (`-a`) | Nom de l'expert dans le journal d'audit et les rapports. |
| `--case` (`-c`) | Identifiant de l'affaire imprimé sur les rapports. |
| `--progress` (`-p`) | bar, jsonl (un événement JSON par ligne) ou none. |
| `--jurisdiction` (`-j`) | Fiche de traçabilité : co (Colombie) ou fr (France). |
| `--tsa-url` | Autorité RFC 3161 (par défaut `http://timestamp.digicert.com`). |
| `--no-timestamp` | Pas de demande d'horodatage (laboratoires hors ligne). |
| `--sign-cert` | Votre certificat `.p12`/`.pfx` : chaque rapport PDF est signé avec lui. |
| `--sign-pass-env` | La variable d'environnement qui contient son mot de passe (par défaut `RV_SIGN_PASSWORD`). |
| `--maps` | Les cartes par image : ela, noise, ghosts ou none (par défaut `ela,noise`). |
| `--copy-move` | on (par défaut) ou off : la recherche de copier-déplacer. |
| `--ela-quality` | Qualité de recompression de la carte ELA, de 1 à 100 (par défaut 95). |
| `--max-pixels` | Les images de plus de pixels ne sont pas décodées (par défaut 100 000 000). |
| `--reference` | Un original connu de l'appareil allégué, auquel chaque élément est comparé. Répétez-la pour plusieurs. |
| `--worker-timeout` | Secondes accordées pour une image (par défaut 120). |
| `--worker-memory` | Limite de mémoire du processus d'analyse en Mio (par défaut 2048). |
| `--fingerprints-db` | Une base d'empreintes supplémentaire (Tâche 6). |
| `--item-reports` | all (par défaut) ou flagged : rapports par fichier seulement pour les fichiers ayant une constatation au-dessus d'informative. |
| `--case-dir` | Le dossier partagé de l'affaire (Tâche 2). |
| `--evidence` (`-E`) | Identifiants des éléments enregistrés à analyser (Tâche 2). |
| `--intake` | hashinv : enregistrer d'abord les éléments avec rv-hashinv (Tâche 2). |
| `--hashinv-exe` | Le programme rv-hashinv à utiliser avec `--intake hashinv` (Tâche 2). |

## Tâche 2 : Analyser des éléments dans un dossier de l'affaire

1. Choisissez un dossier pour l'affaire, sur le volume de l'affaire, par exemple `cases\CASE-2026-014`. rv-imgauth est
   un outil d'analyse : il vérifie chaque fichier par rapport au registre des preuves écrit par l'outil d'entrée,
   rv-hashinv. Il n'écrit jamais le registre lui-même.
2. Enregistrez et analysez en une étape : `--intake hashinv` exécute d'abord rv-hashinv sur les mêmes éléments (il
   crée l'affaire, donnez donc `--case` et `--jurisdiction`). rv-hashinv est cherché dans `--hashinv-exe`,
   `RV_HASHINV`, à côté de rv-imgauth, dans le dossier d'installation de RV HashInv, puis dans `PATH`. Si l'affaire a
   déjà été enregistrée, omettez `--intake hashinv`.

   ```powershell
   rv-imgauth analyze --case-dir cases\CASE-2026-014 --case CASE-2026-014 --jurisdiction co -i evidence -r --intake hashinv --no-timestamp
   ```

3. Lisez la dernière ligne du résumé :

   ```text
     case:   CASE-2026-014 (analysis) verified 15, mismatched 0, not in registry 0
   ```

4. Plus tard, pour analyser de nouveau certains éléments enregistrés, donnez leurs identifiants :

   ```powershell
   rv-imgauth analyze --case-dir cases\CASE-2026-014 --evidence E0001,E0002 --no-timestamp
   ```

**Ce qu'elle écrit :** l'exécution sous `runs/rv-imgauth/<RUN-ID>/logs` et `/reports`, et ses entrées `run_started` et
`run_finished` dans `case-log.jsonl` (avec `--intake hashinv`, rv-hashinv écrit aussi `case.json`, le registre
`evidence/registry.json` et `.csv` et sa propre exécution sous `runs/rv-hashinv/`).

**Comment lire le résultat :** `verified` compte les fichiers dont les empreintes correspondent au registre. Un
fichier qui diffère du registre reçoit la constatation élevée `EVIDENCE_HASH_MISMATCH_WITH_CASE` (il est quand même
analysé) ; un fichier absent du registre reçoit `EVIDENCE_NOT_IN_CASE_REGISTRY` (moyenne). Le code de sortie 3 avant
toute lecture signifie que le dossier de l'affaire n'a pas passé la vérification : rien n'y a été écrit (lancez la
Tâche 4). Le code de sortie 2 signale une erreur d'utilisation, par exemple un dossier qui appartient à une autre
affaire ou un identifiant d'élément inconnu.

## Tâche 3 : Vérifier le journal d'audit d'une exécution

1. Donnez à `verify-log` le dossier des journaux de l'exécution (ou le `audit.jsonl` qu'il contient) :

   ```powershell
   rv-imgauth verify-log rakvor-out\logs\20261126T132030Z-ab84ac
   ```

2. Lisez la sortie :

   ```text
   OK  159 entries, chain intact: rakvor-out\logs\20261126T132030Z-ab84ac\audit.jsonl
       truncation not detectable without a timestamp or case record
       outputs: 248 verified of 248 recorded (md5, sha256)
   ```

3. Si l'exécution est horodatée, ajoutez `--tsa-ca <racines de la TSA.pem>` pour vérifier aussi la chaîne de
   certificats de la TSA par rapport aux certificats racine de la TSA elle-même. Si des cartes ont été consultées dans
   la GUI, la sortie donne aussi `review.jsonl: N entries, chain intact`.

**Ce qu'elle écrit :** rien. Elle lit seulement.

**Comment lire le résultat :** Avec `OK` (code de sortie 0), la vérification n'a trouvé aucune entrée modifiée, supprimée ou réordonnée. `OK` ne concerne que les contrôles effectués. Conservez l'arborescence d'origine. Si vous copiez les journaux seuls, verify-log peut ignorer des rapports et des cartes. Vérifiez le nombre de fichiers vérifiés et ignorés et le motif de chaque omission. Détecter une troncature ou une réécriture complète exige un point d'ancrage externe. `BROKEN` (code de sortie 3) liste un problème par ligne. Le code de
sortie 1 signifie que le journal ou le fichier `--tsa-ca` ne peut pas être lu. La révocation du certificat de la TSA
n'est jamais vérifiée.

## Tâche 4 : Vérifier une affaire entière

1. Lancez `verify-case` sur le dossier qui contient `case.json` ; ajoutez `--rehash` quand les éléments enregistrés sont
   accessibles (chaque élément est relu et comparé au registre) :

   ```powershell
   rv-imgauth verify-case cases\CASE-2026-014
   ```

2. Lisez la sortie (après la Tâche 2 : l'exécution d'entrée de rv-hashinv et les deux exécutions de rv-imgauth) :

   ```text
   OK  case CASE-2026-014: 8 case-log entries, 15 registered items, 3 runs verified: cases\CASE-2026-014
       outputs: 454 verified of 454 recorded by the runs' audit logs
       final case-log entry: #8 9f2c…
       note: a case whose logs were all rewritten, or cut at the end with their run folders, cannot be told from an original: compare the final hash with a copy kept elsewhere
   ```

**Ce qu'elle écrit :** rien. Elle lit seulement.

**Comment lire le résultat :** Avec `OK` (code de sortie 0), les contrôles du journal de l'affaire, du registre, des journaux d'exécution et de revue et des sorties consignées n'ont révélé aucun écart. Les avertissements (par exemple une exécution encore en cours) sont affichés mais ne font pas
échouer la vérification. Un dossier d'exécution que le journal de l'affaire n'annonce pas, ou une exécution terminée
dont la fin y manque, est aussi un problème. Les éléments enregistrés sur un chemin réseau sont nommés, pas ouverts,
sauf si vous ajoutez `--allow-network-paths` : ce chemin a été écrit par la personne qui a créé l'affaire. Ajoutez
`--tsa-ca <fichier de CA>` pour vérifier aussi qui a émis les horodatages ; sans lui, c'est un avertissement. `BROKEN` (code de sortie 3) liste chaque contrôle en échec. Le code de sortie 1 signifie que
le dossier n'est pas un dossier d'affaire (pas de `case.json`).

## Tâche 5 : Ajouter l'horodatage après un travail hors ligne

1. Hors ligne, lancez l'analyse comme d'habitude, ou avec `--no-timestamp` (ou `RV_NO_TIMESTAMP=1`) pour qu'aucune
   demande ne soit envoyée. Sans `--no-timestamp`, le résumé affiche `timestamp: pending`.

   ```powershell
   rv-imgauth analyze -i evidence\edited-gimp.jpg -o offline --no-timestamp
   ```

2. Une fois le réseau revenu, horodatez le dossier des journaux de l'exécution :

   ```powershell
   rv-imgauth timestamp offline\logs\20261126T132521Z-c392d6
   ```

3. Lisez le résultat : `OK  timestamp 2026-11-26T13:25:34Z by http://timestamp.digicert.com covers entry #18`.
   Utilisez `--tsa-url` pour choisir une autre autorité et `--actor` pour nommer l'expert dans la nouvelle entrée
   d'audit.
4. Lancez la Tâche 3 sur le même dossier. Elle affiche maintenant la ligne d'horodatage et `TSA signature valid` :

   ```text
   OK  19 entries, chain intact: offline\logs\20261126T132521Z-c392d6\audit.jsonl
       timestamp 2026-11-26T13:25:34Z by http://timestamp.digicert.com covers entry #18: TSA signature valid (signer: CN=DigiCert SHA256 RSA4096 Timestamp Responder 2026 1,O=DigiCert\, Inc.,C=US); chain not checked (pass --tsa-ca <CA bundle> to validate it)
       truncation not excluded: the timestamp's authority was not checked against a trusted list (use --tsa-ca)
       outputs: 23 verified of 24 recorded (sha256), 1 skipped
       not re-hashed: logs/timestamp-00018.tsr (RFC 3161 token: checked by the timestamp verification)
   ```

**Ce qu'elle écrit :** `timestamp-<SEQ>.tsr` (le jeton RFC 3161) et `timestamp-<SEQ>.json` dans le dossier des
journaux, et l'entrée `timestamp_obtained` dans `audit.jsonl`.

**Comment lire le résultat :** le code de sortie 0 signifie que l'horodatage a été obtenu et journalisé. Le code de
sortie 1 signifie que l'autorité n'a pas pu être jointe ; rien n'a changé, réessayez plus tard. Le code de sortie 3
signifie que le journal est absent ou rompu ; aucun horodatage n'est ajouté à un journal dont la chaîne est rompue. L'horodatage prouve
quand le journal existait, pas que les éléments de preuve sont authentiques. Le journal de revue (`review.jsonl`) est
écrit après l'exécution et n'est pas couvert par son horodatage.

## Tâche 6 : Apprendre un appareil ou un éditeur à l'outil

1. Fabriquez vous-même des originaux connus : prenez des photos avec l'appareil, ou enregistrez des fichiers avec
   l'application ou l'éditeur. N'apprenez qu'à partir de fichiers dont vous pouvez prouver l'origine. La base starter
   de cette version est vide : tant que vous n'avez pas appris d'originaux, chaque JPEG donne `QT_UNKNOWN`.
2. Apprenez l'appareil. Ici, les deux images de référence de l'exemple tiennent lieu de telles photos :

   ```powershell
   rv-imgauth fingerprints learn evidence\reference\ref-1.jpg evidence\reference\ref-2.jpg --label "Phone X camera" --category camera --case LAB-2026-03 --actor "Ana Ruiz"
   ```

3. Lisez le résultat (premières lignes ; les suivantes donnent les chemins de la base et de son journal d'audit, et
   son SHA-256 avant et après) :

   ```text
   LEARNED local-phone-x-camera (Phone X camera, camera) from 2 file(s)
     producer contains: (none)
     creator contains:  Canon | Canon EOS R6
     traits:            qt_sha256=cfe3218ae132279888e3a2b4c6949ea5cfa8df2c92a42e1dac9597d5b622b545, subsampling=4:2:0
   ```

4. Voyez ce que ce poste a appris avec `rv-imgauth fingerprints list --db local` (`--db starter` pour les entrées
   fournies, sans `--db` pour les deux).
5. Exportez la base locale pour un autre PC ou pour la communication à la partie adverse (un fichier existant n'est
   jamais écrasé) ; `--db starter` exporte la base fournie :

   ```powershell
   rv-imgauth fingerprints export --out lab-fingerprints-2026-11.json
   ```

   Sur l'autre PC, donnez-la à l'analyse avec `--fingerprints-db lab-fingerprints-2026-11.json`.

**Ce qu'elle écrit :** `%LOCALAPPDATA%\Rakvor\rv-imgauth\fingerprints.local.json` (la base locale, utilisée par chaque
analyse ultérieure) et son journal des modifications chaîné `fingerprints.audit.jsonl` dans le même dossier ; `export`
écrit le fichier désigné par `--out`. Rien n'est envoyé nulle part.

**Comment lire le résultat :** une correspondance dans une analyse ultérieure (`QT_MATCHES_DEVICE`,
`QT_MATCHES_EDITOR`) est un signal sur le dernier encodeur de l'image, pas sur une personne ni sur un appareil précis ;
les chaînes de logiciel peuvent être falsifiées. Catégories : camera, os, app, editor, messenger, library. Le code de
sortie 1 signale un fichier illisible ou dont on ne peut rien apprendre, une base illisible ou un fichier d'export qui
existe déjà ; le code de sortie 2, une erreur d'utilisation (catégorie inconnue, `--label` absent).

## Autres commandes

| Commande | Ce qu'elle fait |
| --- | --- |
| `rv-imgauth self-test` | Vérifie chaque algorithme d'empreinte avec des valeurs de test publiées. |
| `rv-imgauth fingerprints` | Regroupe `learn`, `list` et `export` (Tâche 6). |
| `rv-imgauth update-check` | Indique si une version plus récente est publiée. Elle ne fait que prévenir : rien n'est téléchargé. `RV_NO_UPDATE_CHECK=1` la désactive. |
| `rv-imgauth describe --json` | Affiche la description de l'outil pour RV Hub. Elle ne lit et n'écrit rien. |

## Codes de sortie

| Code | Signification | Renvoyé par |
| --- | --- | --- |
| 0 | Terminé ; aucune constatation de gravité élevée (commandes de vérification : aucun écart détecté). | toutes les commandes |
| 1 | Erreur d'exécution : entrée introuvable, sortie non inscriptible, journal de l'affaire verrouillé, mauvais mot de passe du certificat, fichier `--fingerprints-db` absent, TSA injoignable (`timestamp` seulement ; `analyze` affiche `timestamp: pending` et continue), dossier qui n'est pas une affaire, autotest en échec, fichier dont on ne peut rien apprendre ou fichier d'export qui existe déjà, ou vérification des mises à jour impossible. | `analyze`, `verify-log`, `verify-case`, `timestamp`, `self-test`, `fingerprints`, `update-check` |
| 2 | Erreur d'utilisation : option inconnue, valeur incorrecte, plus de deux algorithmes, dossier d'une autre affaire, identifiant d'élément inconnu, catégorie d'empreinte inconnue. | toutes les commandes (option inconnue) ; `analyze`, `fingerprints learn` |
| 3 | Au moins une constatation de gravité élevée, un journal d'audit ou de revue rompu, un contrôle de l'affaire en échec ou (pour `update-check`) une version plus récente. | `analyze`, `verify-log`, `verify-case`, `timestamp`, `update-check` |
| 130 | Annulé avec Ctrl+C : des rapports partiels sont écrits et l'annulation figure dans le journal d'audit. | `analyze` |

## Où vont les sorties

```mermaid
flowchart TB
    OUT["--out (par défaut rakvor-out)"] --> L["logs/&lt;RUN-ID&gt;/<br/>audit.jsonl · audit.log · hashes.csv<br/>environment.json · timestamp-SEQ.tsr/.json<br/>review.jsonl (cartes consultées)"]
    OUT --> R["reports/&lt;RUN-ID&gt;/<br/>statistics.json/.LANG.html/.LANG.pdf"]
    R --> I["items/NNNNN-nom/<br/>technical · summary · custody<br/>structure.json · metadata.json · maps/"]
    CASE["--case-dir AFFAIRE"] --> CJ["case-log.jsonl<br/>(case.json, registre : rv-hashinv)"]
    CASE --> RUN["runs/rv-imgauth/&lt;RUN-ID&gt;/<br/>logs/ + reports/"]
    FP["fingerprints learn"] --> DB["%LOCALAPPDATA%\Rakvor\rv-imgauth\<br/>fingerprints.local.json · fingerprints.audit.jsonl"]
```

Sans `--case-dir`, chaque exécution crée `logs/<RUN-ID>/` et `reports/<RUN-ID>/` sous `--out` (par défaut
`.\rakvor-out`, relatif au dossier courant). Avec `--case-dir`, ils vont dans `<CASE>/runs/rv-imgauth/<RUN-ID>/`.
Gardez le dossier des journaux avec les rapports : il documente le travail effectué.
