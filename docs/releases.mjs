// Only offer application packages from the repository's published release.
export function releasePackages(release, repository) {
  const result = { windows: [], macos: [], android: [] };
  if (!release || !Array.isArray(release.assets) || !/^[\w.-]+\/[\w.-]+$/.test(repository)) return result;
  const prefix = `https://github.com/${repository}/releases/download/`;
  for (const asset of release.assets) {
    if (typeof asset.name !== "string" || typeof asset.browser_download_url !== "string" ||
        !asset.browser_download_url.toLowerCase().startsWith(prefix.toLowerCase())) continue;
    // Existing releases retain their original filenames after a rename.
    const name = asset.name.toLowerCase().replace(/^reqflow(?=[._-])/, "fetchrelay");
    if (name === "fetchrelay.exe") result.windows.push({ label: "Windows x64 (.exe)", url: asset.browser_download_url });
    if (name === "fetchrelay-macos-x86_64.dmg") result.macos.push({ label: "macOS Intel (.dmg)", url: asset.browser_download_url });
    if (name === "fetchrelay-macos-universal.dmg") result.macos.push({ label: "macOS universal (.dmg)", url: asset.browser_download_url });
    const match = /^fetchrelay-windows-(x86_64|aarch64)\.zip$/.exec(name);
    if (match) result.windows.push({ label: match[1] === "x86_64" ? "Windows x64 (ZIP)" : "Windows ARM64 (ZIP)", url: asset.browser_download_url });
    if (/^fetchrelay[-_].*\.apk$/.test(name)) result.android.push({ label: "Android (APK)", url: asset.browser_download_url });
  }
  return result;
}

const translations = new Map();
function translated(element, es, en) {
  translations.set(element, { es, en });
  element.textContent = document.documentElement.lang === "en" ? en : es;
}
function updateTranslations() {
  for (const [element, value] of translations) element.textContent = value[document.documentElement.lang === "en" ? "en" : "es"];
}

async function initialize() {
  const configured = document.querySelector('meta[name="fetchrelay-repository"]').content;
  const inferred = location.hostname.endsWith(".github.io")
    ? `${location.hostname.slice(0, -10)}/${location.pathname.split("/").filter(Boolean)[0] || ""}` : "";
  const repository = /^[\w.-]+\/[\w.-]+$/.test(configured) ? configured : inferred;
  if (!/^[\w.-]+\/[\w.-]+$/.test(repository)) {
    const status = document.querySelector("#release-status");
    translated(status, "La consulta de versiones está disponible en la web publicada.", "Release lookup is available on the published website.");
    new MutationObserver(updateTranslations).observe(document.documentElement, { attributes: true, attributeFilter: ["lang"] });
    return;
  }
  const cloneUrl = document.querySelector("#clone-url");
  if (cloneUrl) cloneUrl.textContent = `https://github.com/${repository}.git`;
  document.querySelectorAll("[data-repository]").forEach(link => {
    link.href = `https://github.com/${repository}`;
  });
  const releaseUrl = `https://github.com/${repository}/releases`;
  document.querySelector("[data-release-link]").href = releaseUrl;
  const status = document.querySelector("#release-status");
  new MutationObserver(updateTranslations).observe(document.documentElement, { attributes: true, attributeFilter: ["lang"] });
  try {
    const response = await fetch(`https://api.github.com/repos/${repository}/releases/latest`, { headers: { Accept: "application/vnd.github+json" } });
    if (response.status === 404) {
      translated(status, "Todavía no hay versiones publicadas.", "No releases have been published yet.");
      return;
    }
    if (!response.ok) throw new Error(`GitHub HTTP ${response.status}`);
    const release = await response.json();
    const packages = releasePackages(release, repository);
    translated(status, `Última versión: ${release.tag_name}`, `Latest release: ${release.tag_name}`);
    for (const platform of ["windows", "macos", "android"]) {
      const container = document.querySelector(`#${platform}-downloads`);
      for (const asset of packages[platform]) {
        const link = document.createElement("a");
        link.className = "button primary";
        link.href = asset.url;
        link.textContent = asset.label;
        container.append(link);
      }
      if (packages[platform].length) document.querySelector(`#${platform}-status`).hidden = true;
    }
  } catch (_) {
    translated(status, "No se pudieron consultar las versiones. Abre Todas las versiones en GitHub.", "Could not check releases. Open All releases on GitHub.");
  }
}
if (typeof document !== "undefined") initialize();
