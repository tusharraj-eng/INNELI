import * as vscode from 'vscode';
import { LanguageClient, LanguageClientOptions, ServerOptions, TransportKind } from 'vscode-languageclient/node';
let client: LanguageClient | undefined;
export async function activate(context: vscode.ExtensionContext): Promise<void> {
  const config=vscode.workspace.getConfiguration('inneli');
  if (!config.get<boolean>('enableLanguageServer', true)) return;
  const serverPath=config.get<string>('serverPath','inneli');
  const serverOptions: ServerOptions={command:serverPath,args:['lsp'],transport:TransportKind.stdio};
  const clientOptions:LanguageClientOptions={documentSelector:[{scheme:'file',language:'inneli'}]};
  client=new LanguageClient('inneliLanguageServer','INNELI Language Server',serverOptions,clientOptions);
  context.subscriptions.push(client);
  await client.start();
}
export async function deactivate(): Promise<void> { if(client) await client.stop(); }
