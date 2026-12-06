// The two bits of Node's `process` this extension reads. Declared here so the
// only type package needed is @types/vscode.
declare const process: {
    readonly platform: string;
    readonly env: { readonly [name: string]: string | undefined };
};
