## Nouveautés de Rust Desktop Icons 1.4.1

### Nouveau

- **Hauteur automatique sur les barres latérales :** une zone dont la barre de titre est sur le côté a maintenant une vraie hauteur automatique. Tirez son bord gauche ou droit pour régler la largeur, la hauteur suit les icônes. Les zones de ce type qui avaient déjà la hauteur automatique changent une fois de largeur : vérifiez-les après la mise à jour (issue #6).

### Améliorations

- **Les portails signalent un dossier absent :** une zone portail dont le dossier a disparu (disque débranché, dossier réseau hors ligne) affiche « Dossier indisponible » et se recharge d'elle-même dans les 10 secondes quand le dossier revient.
- **Fini les échecs silencieux :** un message vous prévient quand un raccourci est déjà utilisé par une autre action ou pris par un autre programme, quand le presse-papiers, le glisser-déposer ou le tri automatique ne peuvent pas fonctionner, quand une zone a déjà 64 onglets, et quand les icônes système ou le démarrage avec Windows ne peuvent pas être enregistrés.
- **Mises à jour et icônes masquées plus sûres :** l'installateur de mise à jour et le module chargé dans l'Explorateur restent verrouillés entre leur vérification et leur utilisation : personne ne peut les remplacer entre-temps.
- **Affichage plus rapide :** le cache d'icônes grandit avec la taille des icônes, les miniatures sont moins recopiées et un changement d'onglet ne dessine plus la zone deux fois.

### Corrections

- **La réparation fonctionne après une mise à jour automatique :** l'installateur de mise à jour est maintenant gardé dans le dossier de l'appli au lieu d'être supprimé : réparer ou réinstaller l'appli depuis Applications et fonctionnalités ou le MSI n'échoue plus avec l'erreur 1603 (issue #5).
- **Les barres latérales réglées sur un nombre exact de lignes n'affichent plus de barre de défilement** (issue #6).
- **La molette défile dans le bon sens** sur les zones dont la barre de titre est en bas.
- **Une zone enroulable garde la taille que vous lui donnez** quand vous la redimensionnez ouverte.
- **Les règles de tri d'une zone ou d'un onglet supprimé disparaissent avec lui :** elles n'envoient plus de fichiers dans la prochaine zone créée.
- **Le tri automatique ne range jamais tout le bureau** quand le dossier Bureau est illisible un instant (OneDrive, réseau).
- **Renommer une icône n'écrase jamais un fichier** apparu entre-temps sous le même nom.
- **L'import n'accepte que les sauvegardes :** un autre fichier JSON est refusé, et pour une sauvegarde antérieure à la 1.3, l'appli demande si elle vient de ce PC.
- **Les « & » réapparaissent dans les menus,** par exemple dans les titres de zones.
- **Annuler couvre plus d'actions :** enrouler une zone par double-clic, en créer une depuis le clic droit du bureau et régler un raccourci peuvent être annulés, et un Ctrl+Z ultérieur ne les annule plus en silence.
- **Le mode confidentialité masque davantage :** les noms restent masqués après le survol d'une zone en mode caméléon, un dossier ouvert dans une zone n'affiche plus son nom, et la recherche les garde masqués quand « Les afficher » est réglé sur Jamais.
- **Les miniatures reviennent** après Rétablir par défaut, Remettre toutes les zones sur ces réglages ou un passage en affichage Liste.
- **Mises à jour :** une vérification faite pendant une installation ne lance plus une seconde installation.
- **Garder les fichiers sur le bureau :** le désactiver ne fige plus l'appli 2 secondes toutes les 3 secondes, et les icônes ne restent plus masquées jusqu'à une minute.
- **Filtre :** ouvrir un dossier efface le filtre, et cliquer ou survoler la barre pendant la saisie d'un filtre ne change plus d'onglet.
- **Zones sans barre de titre :** la barre ne reste plus invisible quand elle apparaît pendant un fondu.
- **Chargement :** une zone ne peut plus rester bloquée en chargement, et les fichiers aux chemins très longs ont leur nom.
