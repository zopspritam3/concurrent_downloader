// Listen for new downloads
chrome.downloads.onCreated.addListener(async (downloadItem) => {
  const url = downloadItem.url;

  // Ignore chrome-extension:// and blob: URLs if you want
  if (!url.startsWith("http")) return;

  try {
    // Send URL to local Rust program
    await fetch("http://127.0.0.1:3030/add", {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({ url }),
    });

    // Optional: cancel the browser's own download
    // chrome.downloads.cancel(downloadItem.id);
  } catch (err) {
    console.error("Failed to send to Rust downloader:", err);
  }
});
