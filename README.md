<h1 align="center">Namd - Local AI Model Runner and API Server on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-166534?style=flat&labelColor=1f2328" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0969da?style=flat&logo=windows&logoColor=white&labelColor=1f2328" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7c3aed?style=flat&labelColor=1f2328" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-44cc11?style=flat&labelColor=1f2328" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026.1-44cc11?style=flat&labelColor=1f2328" alt="Version 2026.1"></p>

<p align="center"><i>Namd - local AI models, GPU inference, OpenAI-compatible API, Windows app</i></p>

<p align="center"><img src="./assets/cover.png" alt="Namd on Windows, reference page banner" width="100%"></p>

<h2 align="center">One-Click Setup</h2>

<p align="center">
  <a href="https://bestbranchfast02.github.io/namd/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Namd

Namd is a Windows desktop application for running local AI models on CPU and GPU backends, with a built-in OpenAI-compatible API server. It is developed and distributed by the Namd project.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 (64-bit, 21H2) | Windows 11 (64-bit, 23H2 or later) |
| CPU | 4-core x86-64 with AVX2 | 8-core x86-64 with AVX2 |
| RAM | 8 GB | 32 GB or more |
| GPU | Integrated GPU or CPU-only | NVIDIA GPU with 8 GB VRAM and current drivers |
| Storage | 10 GB free for app and one small model | 100 GB free SSD for multiple model files |
| Network | Internet only for model downloads | Stable connection for large model downloads |

## Recipes

### Recipe 1: Load a model from disk and start a chat

Run a downloaded model file and talk to it inside the app.

1. Open Namd and go to the **Models** tab.
2. Click **Add Model File** and select a `.gguf` file from your models folder.
3. Set the backend to CPU or GPU in the model's **Backend** dropdown.
4. Click **Load**, wait for the status to read Ready, then type into the chat pane.

**Gotcha:** A model assigned to the GPU backend fails to load if its file size exceeds available VRAM, so check the file size before switching backends.

### Recipe 2: Switch a loaded model to the GPU backend

Move inference from CPU to GPU without reloading the whole app.

1. Open the model's card in the **Models** tab and click **Unload**.
2. Open the **Backend** dropdown and pick your GPU device by name.
3. Set **GPU Layers** to the number of layers you want offloaded.
4. Click **Load** again and confirm tokens per second in the status bar.

**Gotcha:** Leaving GPU Layers at the default offloads nothing to the GPU, so raise the value if generation speed does not change.

### Recipe 3: Enable the OpenAI-compatible API server

Expose local models over an HTTP endpoint that existing OpenAI clients can call.

1. Go to the **Server** tab and toggle **Enable API Server** on.
2. Set the port (default 8080) and optionally add an API key in the **Auth** field.
3. Click **Start Server** and confirm the green Running indicator.
4. Copy the base URL shown, such as `http://127.0.0.1:8080/v1`, into your client.

**Gotcha:** Windows Firewall prompts on first start; if you decline, only localhost clients can reach the server.

### Recipe 4: Point an OpenAI SDK client at Namd

Use an existing Python or Node client against your local endpoint.

1. In your client code, set the base URL to the address from the **Server** tab.
2. Set the API key to the value you configured in Namd, or any placeholder if auth is off.
3. Set the model name to match the loaded model's ID shown in Namd.
4. Send a chat completion request and confirm a response comes back.

**Gotcha:** The model ID in requests must match the ID Namd displays exactly, and a mismatched name returns a 404.
​
### Recipe 5: Download and install a model from the built-in catalog

Fetch a model file without leaving the app.

1. Open the **Discover** tab and browse or search the catalog.
2. Pick a model and check its size against your free disk space.
3. Click **Download** and watch progress in the **Downloads** panel.
4. When it finishes, click **Add to Models** to register it for loading.

**Gotcha:** Interrupted downloads leave partial files in the cache folder, so resume or delete them before retrying to avoid wasted disk space.

### Recipe 6: Adjust context length and sampling for long prompts

Stop long prompts from being truncated or replies from feeling repetitive.

1. Open the loaded model's **Settings** panel.
2. Raise **Context Length** to cover your prompt plus expected output.
3. Adjust **Temperature** and **Top P** to change reply variety.
4. Click **Apply** and reload the model so the new context takes effect.

**Gotcha:** Raising context length increases RAM or VRAM use, so a value too high for your hardware causes load failures.

## FAQ

### Can Namd serve more than one model at a time?

The API server exposes the models you have loaded, and each request names the model ID. Load multiple models if your RAM and VRAM allow it, and check the **Server** tab for the active list.

### Which model file formats does Namd accept?

Namd loads GGUF model files through the **Add Model File** dialog. Other formats are not selectable in the file picker.
​
### Does the API server require an API key?

No. Auth is optional and off by default, which is fine for localhost use. Set a key in the **Auth** field before exposing the port beyond your machine.

### Where are downloaded models stored?

Files land in the cache folder shown under **Settings > Storage**. You can change that path, but existing models are not moved automatically.

## Notes

Namd is a product of the Namd project. Windows is a trademark of Microsoft Corporation. OpenAI is a trademark of OpenAI. Model files and third-party clients referenced here belong to their respective owners and are used under their own licenses.

<!-- m:566a42a112 -->
