import * as vscode from "vscode";

const TERMINAL_NAME = "Monsoon";
const isWindows = process.platform === "win32";

// The install lines from the main README.md, one per system.
const INSTALL_MAC_LINUX =
    "curl -fsSL https://raw.githubusercontent.com/Sambit1110/monsoon/main/install.sh | sh";
const INSTALL_WINDOWS =
    "irm https://raw.githubusercontent.com/Sambit1110/monsoon/main/install.ps1 | iex";

export function activate(context: vscode.ExtensionContext): void {
    context.subscriptions.push(
        vscode.commands.registerCommand("monsoon.runFile", runFile),
    );
}

export function deactivate(): void {}

async function runFile(uri?: vscode.Uri): Promise<void> {
    const editor = vscode.window.activeTextEditor;
    const document = uri
        ? await vscode.workspace.openTextDocument(uri)
        : editor?.document;
    if (!document || document.languageId !== "monsoon") {
        vscode.window.showInformationMessage("Open a .mon file first, then press Run.");
        return;
    }
    if (document.isUntitled) {
        vscode.window.showInformationMessage(
            "Save this file with a name ending in .mon first, then press Run.",
        );
        return;
    }
    if (document.isDirty && !(await document.save())) {
        return;
    }

    const monsoon = await findMonsoon();
    if (!monsoon) {
        showInstallMessage();
        return;
    }

    let terminal = vscode.window.terminals.find(
        (t) => t.name === TERMINAL_NAME && t.exitStatus === undefined,
    );
    if (terminal) {
        // Stop a program that is still running (for example, waiting at `ask`),
        // so the new command isn't typed in as its answer.
        terminal.sendText("\u0003", false);
    } else {
        terminal = vscode.window.createTerminal(TERMINAL_NAME);
    }
    terminal.show();
    terminal.sendText(`${monsoon} run ${quote(document.uri.fsPath)}`);
}

// How to call Monsoon from the terminal, or undefined if it isn't installed.
async function findMonsoon(): Promise<string | undefined> {
    const exe = isWindows ? "monsoon.exe" : "monsoon";
    const sep = isWindows ? ";" : ":";
    for (const dir of (process.env.PATH ?? process.env.Path ?? "").split(sep)) {
        if (dir && (await exists(joinPath(dir, exe)))) {
            return "monsoon";
        }
    }
    // Just installed, but VS Code was opened before, so its PATH is out of date:
    // use the full path to where the install line puts it.
    const home = isWindows ? process.env.LOCALAPPDATA : process.env.HOME;
    if (home) {
        const full = isWindows
            ? joinPath(home, "Monsoon", "bin", exe)
            : joinPath(home, ".monsoon", "bin", exe);
        if (await exists(full)) {
            const shell = vscode.env.shell.toLowerCase();
            const powershell = shell.includes("powershell") || shell.includes("pwsh");
            return (powershell ? "& " : "") + quote(full);
        }
    }
    return undefined;
}

function showInstallMessage(): void {
    const line = isWindows ? INSTALL_WINDOWS : INSTALL_MAC_LINUX;
    const where = isWindows ? "PowerShell" : "a terminal";
    const copy = "Copy install line";
    vscode.window
        .showErrorMessage(
            `Monsoon isn't installed yet. To install it, paste this into ${where}: ` +
                `${line}  Then press Run again.`,
            copy,
        )
        .then((choice) => {
            if (choice === copy) {
                vscode.env.clipboard.writeText(line);
            }
        });
}

async function exists(path: string): Promise<boolean> {
    try {
        await vscode.workspace.fs.stat(vscode.Uri.file(path));
        return true;
    } catch {
        return false;
    }
}

function joinPath(...parts: string[]): string {
    const sep = isWindows ? "\\" : "/";
    return parts.map((p, i) => (i === 0 ? p.replace(/[\\/]+$/, "") : p)).join(sep);
}

// Quote a path for the terminal's shell.
function quote(path: string): string {
    if (isWindows || !/["$`\\!]/.test(path)) {
        return `"${path}"`;
    }
    return `'${path.replace(/'/g, `'\\''`)}'`;
}
