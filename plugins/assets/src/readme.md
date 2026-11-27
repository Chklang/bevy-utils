# Une fonction JS pour afficher dans la console le debug d'un AssetFiles

```javascript
/**
 * Parse et formate une sortie Debug Rust de type AssetFiles en arborescence lisible.
 * @param {string} rustOutput - La chaîne brute issue du println!()
 * @returns {string} - Le texte formaté
 */
function formatRustAssetDebug(rustOutput) {
  // 1. Extraction à partir du premier "AssetDirectory"
  const startIndex = rustOutput.indexOf("AssetDirectory");
  if (startIndex === -1) return "Format invalide : 'AssetDirectory' introuvable.";
  
  let cleanStr = rustOutput.slice(startIndex);

  // 2. Conversion de la syntaxe Rust Debug en JSON valide
  cleanStr = cleanStr
    // Supprime les wrappers d'enums (Directory(, File()
    .replace(/\b(Directory|File)\s*\(/g, "")
    // Supprime les noms de structs (AssetDirectory {, AssetFile {)
    .replace(/\b(AssetDirectory|AssetFile)\s*\{/g, "{")
    // Supprime les parenthèses fermantes des enums (ex: } ) devient })
    .replace(/\}\s*\)/g, "}")
    // Supprime les accolades et parenthèses fermantes restantes à la toute fin (liées à Res(AssetFiles { ... }))
    .replace(/[\}\)]+$/, "")
    // Met des guillemets autour des clés (name:, entries:, size:)
    .replace(/(\b\w+\b)\s*:/g, '"$1":');

  let treeData;
  try {
    treeData = JSON.parse(cleanStr);
  } catch (error) {
    return "Erreur lors du parsing de la sortie Rust : " + error.message;
  }

  // 3. Conversion des octets en taille lisible
  function formatBytes(bytes) {
    if (bytes === 0) return "0 o";
    const units = ["o", "Ko", "Mo", "Go"];
    const i = Math.floor(Math.log(bytes) / Math.log(1024));
    return (bytes / Math.pow(1024, i)).toFixed(i === 0 ? 0 : 2) + " " + units[i];
  }

  // 4. Construction récursive de l'arborescence visuelle
  function buildTree(node, prefix = "", isLast = true, isRoot = true) {
    let result = "";
    const connector = isRoot ? "" : isLast ? "└── " : "├── ";
    const isDirectory = Array.isArray(node.entries);

    if (isDirectory) {
      result += `${prefix}${connector}📁 ${node.name}/\n`;
      
      // Tri : dossiers en premier, puis ordre alphabétique
      const sortedEntries = [...node.entries].sort((a, b) => {
        const aIsDir = Array.isArray(a.entries);
        const bIsDir = Array.isArray(b.entries);
        if (aIsDir !== bIsDir) return bIsDir - aIsDir;
        return a.name.localeCompare(b.name);
      });

      const childPrefix = isRoot ? "" : prefix + (isLast ? "    " : "│   ");
      sortedEntries.forEach((child, index) => {
        const lastChild = index === sortedEntries.length - 1;
        result += buildTree(child, childPrefix, lastChild, false);
      });
    } else {
      result += `${prefix}${connector}📄 ${node.name} (${formatBytes(node.size)})\n`;
    }

    return result;
  }

  return buildTree(treeData);
}

// --- TEST ---
const rawLog = `All files : Res(AssetFiles {... })`;

console.log(formatRustAssetDebug(rawLog));
```