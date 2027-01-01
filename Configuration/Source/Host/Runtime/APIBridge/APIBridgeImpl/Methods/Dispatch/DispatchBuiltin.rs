//! # Host::Runtime::APIBridge::APIBridgeImpl::Methods::Dispatch::DispatchBuiltin: Dispatch one built-in method through the shared facade
//!
//! ## Contract
//!
//! - Dispatch one built-in method through the shared facade.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl APIBridgeAPIBridgeImpl {

	/// Dispatch one built-in method through the shared facade.
	pub(in crate::Host::Runtime::APIBridge) async fn DispatchBuiltin(
		&self,

		extension_id:&str,

		method:&str,

		args:&[serde_json::Value],
	) -> Result<serde_json::Value> {
		if Self::IsEventMethod(method) {
			self.RecordSubscription(extension_id, method);
		} else if Self::IsProviderRegistration(method) {
			let ID = Arg_Provider_ID(args, method);

			self.RecordProviderRegistration(extension_id, method, &ID);
		}

		let API = &self.api;

		match method {
			"api.dispose" => {
				let Handles = Arg_Handles(args);

				if Handles.is_empty() {
					return Err(anyhow::anyhow!(
						"api.dispose needs a handle string, object or array"
					));
				}

				let mut Disposed = Vec::new();

				for Handle in Handles {
					if self.DisposeHandle(&Handle) {
						Disposed.push(Handle);
					}
				}

				Ok(serde_json::json!({
					"disposed": Disposed,
				}))
			},

			"env.appName" => Ok(serde_json::json!(API.env.AppName())),

			"env.appRoot" => Ok(serde_json::json!(API.env.AppRoot())),

			"env.appHost" => Ok(serde_json::json!(API.env.AppHost())),

			"env.language" => Ok(serde_json::json!(API.env.Language())),

			"env.machineId" => Ok(serde_json::json!(API.env.MachineID())),

			"env.sessionId" => Ok(serde_json::json!(API.env.SessionID())),

			"env.remoteName" => Ok(serde_json::json!(API.env.RemoteName())),

			"env.shell" => Ok(serde_json::json!(API.env.Shell())),

			"env.uiKind" => Ok(serde_json::json!(API.env.UIKind())),

			"env.uriScheme" => Ok(serde_json::json!(API.env.URIScheme())),

			"env.logLevel" => Ok(serde_json::json!(API.env.LogLevel())),

			"env.isMac" => Ok(serde_json::json!(API.env.IsMac())),

			"env.isWindows" => Ok(serde_json::json!(API.env.IsWindows())),

			"env.isLinux" => Ok(serde_json::json!(API.env.IsLinux())),

			"env.isNewAppInstall" => {
				Ok(serde_json::json!(API.env.IsNewAppInstall()))
			},

			"env.isTelemetryEnabled" => {
				Ok(serde_json::json!(API.env.IsTelemetryEnabled()))
			},

			"env.isPortable" => Ok(serde_json::json!(API.env.IsPortable())),

			"env.isWeb" => Ok(serde_json::json!(API.env.IsWeb())),

			"env.isMobile" => Ok(serde_json::json!(API.env.IsMobile())),

			"env.getEnvVar" => {
				Ok(serde_json::json!(
					API.env.GetEnvVar(Arg_Str(args, 0, method)?)
				))
			},

			"env.createTelemetryLogger" => {
				// A telemetry logger is a real object: a stable handle, the
				// extension that owns it and the sender configuration. The
				// logger's own `logUsage`/`logError`/`dispose` methods are
				// host-routed through the returned handle.
				let Options =
					args.first().cloned().unwrap_or(serde_json::Value::Null);

				let Target = format!(
					"env.createTelemetryLogger-{}",

					Hosted::Identity::UUID::Mint()
				);

				let Extra = serde_json::json!({
					"logError": true,
					"logUsage": true,
					"onDidChangeLogLevel": true,
					"options": Options,
					"owner": extension_id,
				});

				Ok(self.Handle_Result(
					extension_id,

					method,

					&Target,

					Disposable::WithCallback(Box::new(|| {})),

					Extra,
				))
			},

			"env.clipboard.readText" => {
				Ok(serde_json::json!(
					API.env
						.ClipboardReadText()
						.await
						.map_err(|e| anyhow::anyhow!("{}", e))?
				))
			},

			"env.clipboard.writeText" => {
				API.env
					.ClipboardWriteText(Arg_Str(args, 0, method)?)
					.await
					.map_err(|e| anyhow::anyhow!("{}", e))?;

				Ok(serde_json::json!(true))
			},

			"env.openExternal" => {
				Ok(serde_json::json!(
					API.env
						.OpenExternal(Arg_URI(args, 0, method)?)
						.await
						.map_err(|e| anyhow::anyhow!("{}", e))?
				))
			},

			"env.asExternalUri" => {
				Ok(serde_json::json!(
					API.env
						.AsExternalURI(Arg_URI(args, 0, method)?)
						.await
						.map_err(|e| anyhow::anyhow!("{}", e))?
				))
			},

			"commands.getCommands" => {
				let mut IDs = API.commands.GetCommands();

				IDs.extend(self.GetBridgeCommands());

				IDs.sort();

				IDs.dedup();

				Ok(serde_json::json!(IDs))
			},

			"commands.registerCommand" => {
				let ID = Arg_Str(args, 0, method)?;

				// Append this extension to the command's owner list without
				// duplicating it: a second extension registering the same id
				// must not overwrite the first owner's route.
				let mut Owners = self
					.command_registrations
					.get_cloned(&ID)
					.unwrap_or_default();

				if !Owners.iter().any(|Owner| Owner.as_str() == extension_id) {
					Owners.push(extension_id.to_string());

					let _ =
						self.command_registrations.insert(ID.clone(), Owners);
				}

				let _ = API
					.commands
					.RegisterHostCommand(ID.clone())
					.map_err(|e| anyhow::anyhow!("{}", e))?;

				Ok(self.Handle_Result(
					extension_id,

					method,

					&ID,

					Disposable::new(),

					serde_json::json!({ "id": ID.clone() }),
				))
			},

			"commands.registerTextEditorCommand" => {
				let ID = Arg_Str(args, 0, method)?;

				let mut Owners = self
					.text_editor_command_registrations
					.get_cloned(&ID)
					.unwrap_or_default();

				if !Owners.iter().any(|Owner| Owner.as_str() == extension_id) {
					Owners.push(extension_id.to_string());

					let _ = self
						.text_editor_command_registrations
						.insert(ID.clone(), Owners);
				}

				let _ = API
					.commands
					.RegisterHostTextEditorCommand(ID.clone())
					.map_err(|e| anyhow::anyhow!("{}", e))?;

				Ok(self.Handle_Result(
					extension_id,

					method,

					&ID,

					Disposable::new(),

					serde_json::json!({ "id": ID.clone() }),
				))
			},

			"commands.executeCommand" => {
				let ID = Arg_Str(args, 0, method)?;

				let CommandArgs = if args.len() > 1 {
					args[1..].to_vec()
				} else {
					Vec::new()
				};

				let Provider = if self.command_registrations.contains_key(&ID) {
					Some("commands.registerCommand")
				} else if self
					.text_editor_command_registrations
					.contains_key(&ID)

				{
					Some("commands.registerTextEditorCommand")
				} else {
					None
				};

				if let Some(Provider) = Provider {
					if let Some(Value) = self
						.InvokeProviderCallback(
							Provider,

							&ID,

							"execute",

							serde_json::json!(CommandArgs.clone()),
						)
						.await?
					{
						return Ok(Value);
					}
				}

				Ok({
					let Eliminated:serde_json::Value = API
						.commands
						.ExecuteCommand(ID, CommandArgs)
						.await
						.map_err(|e| anyhow::anyhow!("{}", e))?;

					Eliminated
				})
			},

			"extensions.all" => Ok(serde_json::json!(API.extensions.all())),

			"extensions.getExtension" => {
				Ok(serde_json::json!(
					API.extensions.GetExtension(Arg_Str(args, 0, method)?)
				))
			},

			"extensions.onDidChange" => {
				Ok(self.Event_Handle(
					extension_id,

					method,

					args,

					API.extensions.OnDidChange(),
				))
			},

			"workspace.workspaceFolders" => {
				Ok(serde_json::json!(API.workspace.WorkspaceFolders()))
			},

			"workspace.asRelativePath" => {
				Ok(serde_json::json!(
					API.workspace.AsRelativePath(&Arg_Str(args, 0, method)?)
				))
			},

			"workspace.getConfiguration" => {
				Ok(API
					.workspace
					.GetConfiguration(
						args.first()
							.and_then(serde_json::Value::as_str)
							.map(String::from),
					)
					.Snapshot())
			},

			"workspace.encode" => {
				let Options = args.get(1).cloned();

				Ok(serde_json::json!(
					API.workspace
						.Encode(&Arg_Str(args, 0, method)?, Options)
						.await
						.map_err(|e| anyhow::anyhow!("{}", e))?
				))
			},

			"workspace.decode" => {
				let Options = args.get(1).cloned();

				Ok(serde_json::json!(
					API.workspace
						.Decode(&Arg_Bytes(args, 0, method)?, Options)
						.await
						.map_err(|e| anyhow::anyhow!("{}", e))?
				))
			},

			"workspace.fs.readFile" => {
				Ok(serde_json::json!(
					API.workspace
						.fs
						.ReadFile(&Arg_URI(args, 0, method)?)
						.await
						.map_err(|e| anyhow::anyhow!("{}", e))?
				))
			},

			"workspace.fs.writeFile" => {
				let URI = Arg_URI(args, 0, method)?;

				API.workspace
					.fs
					.WriteFile(&URI, &Arg_Bytes(args, 1, method)?)
					.await
					.map_err(|e| anyhow::anyhow!("{}", e))?;

				Ok(serde_json::json!(true))
			},

			"workspace.fs.stat" => {
				Ok(serde_json::json!(
					API.workspace
						.fs
						.Stat(&Arg_URI(args, 0, method)?)
						.await
						.map_err(|e| anyhow::anyhow!("{}", e))?
				))
			},

			"workspace.fs.readDirectory" => {
				Ok(serde_json::json!(
					API.workspace
						.fs
						.ReadDirectory(&Arg_URI(args, 0, method)?)
						.await
						.map_err(|e| anyhow::anyhow!("{}", e))?
				))
			},

			"workspace.fs.createDirectory" => {
				API.workspace
					.fs
					.CreateDirectory(&Arg_URI(args, 0, method)?)
					.await
					.map_err(|e| anyhow::anyhow!("{}", e))?;

				Ok(serde_json::json!(true))
			},

			"workspace.fs.delete" => {
				let Options = args.get(1).cloned();

				API.workspace
					.fs
					.Delete(&Arg_URI(args, 0, method)?, Options)
					.await
					.map_err(|e| anyhow::anyhow!("{}", e))?;

				Ok(serde_json::json!(true))
			},

			"workspace.fs.rename" => {
				let Source = Arg_URI(args, 0, method)?;

				let Options = args.get(2).cloned();

				API.workspace
					.fs
					.Rename(&Source, &Arg_URI(args, 1, method)?, Options)
					.await
					.map_err(|e| anyhow::anyhow!("{}", e))?;

				Ok(serde_json::json!(true))
			},

			"workspace.fs.copy" => {
				let Source = Arg_URI(args, 0, method)?;

				let Options = args.get(2).cloned();

				API.workspace
					.fs
					.Copy(&Source, &Arg_URI(args, 1, method)?, Options)
					.await
					.map_err(|e| anyhow::anyhow!("{}", e))?;

				Ok(serde_json::json!(true))
			},

			"workspace.findFiles" => {
				Ok(serde_json::json!(
					API.workspace
						.FindFiles(
							Arg_Stringish(args, 0),

							Arg_Stringish(args, 1)
						)
						.await
						.map_err(|e| anyhow::anyhow!("{}", e))?
				))
			},

			"workspace.openTextDocument" => {
				Ok(serde_json::json!(
					API.workspace
						.OpenTextDocument(Arg_URI(args, 0, method)?)
						.await
						.map_err(|e| anyhow::anyhow!("{}", e))?
				))
			},

			"workspace.applyEdit" => {
				let Edit =
					args.first().cloned().unwrap_or(serde_json::Value::Null);

				Ok(API
					.workspace
					.ApplyEdit(Edit)
					.await
					.map_err(|e| anyhow::anyhow!("{}", e))?)
			},

			"workspace.getWorkspaceFolder" => {
				Ok(serde_json::json!(
					API.workspace
						.GetWorkspaceFolder(&Arg_URI(args, 0, method)?)
				))
			},

			"workspace.name" => Ok(serde_json::json!(API.workspace.Name())),

			"workspace.rootPath" => {
				Ok(serde_json::json!(API.workspace.RootPath()))
			},

			"workspace.workspaceFile" => {
				Ok(serde_json::json!(API.workspace.WorkspaceFile()))
			},

			"workspace.isTrusted" => {
				Ok(serde_json::json!(API.workspace.IsTrusted()))
			},

			"workspace.textDocuments" => {
				Ok(serde_json::json!(API.workspace.TextDocuments()))
			},

			"workspace.save" => {
				let URI = args
					.first()
					.and_then(serde_json::Value::as_str)
					.map(String::from);

				API.workspace
					.Save(URI)
					.await
					.map_err(|e| anyhow::anyhow!("{}", e))?;

				Ok(serde_json::json!(true))
			},

			"workspace.saveAll" => {
				let IncludeUntitled = args
					.first()
					.and_then(serde_json::Value::as_bool)
					.unwrap_or(false);

				API.workspace
					.SaveAll(IncludeUntitled)
					.await
					.map_err(|e| anyhow::anyhow!("{}", e))?;

				Ok(serde_json::json!(true))
			},

			"workspace.saveAs" => {
				Ok(serde_json::json!(
					API.workspace
						.SaveAs(Arg_URI(args, 0, method)?)
						.await
						.map_err(|e| anyhow::anyhow!("{}", e))?
				))
			},

			"workspace.openNotebookDocument" => {
				Ok(serde_json::json!(
					API.workspace
						.OpenNotebookDocument(Arg_URI(args, 0, method)?)
						.await
						.map_err(|e| anyhow::anyhow!("{}", e))?
				))
			},

			"workspace.updateWorkspaceFolders" => {
				Ok(serde_json::json!(
					API.workspace
						.UpdateWorkspaceFolders(
							args.first()
								.and_then(serde_json::Value::as_u64)
								.map(|Value| Value as u32),

							args.get(1)
								.and_then(serde_json::Value::as_u64)
								.map(|Value| Value as u32),

							args.get(2)
								.and_then(serde_json::Value::as_array)
								.map(|Items| {
									Items
										.iter()
										.filter_map(|Item| {
											serde_json::from_value::<
												WorkspaceFolder,
											>(
												Item.clone()
											)
											.ok()
										})
										.collect::<Vec<WorkspaceFolder>>()
								})
						)
						.await
						.map_err(|e| anyhow::anyhow!("{}", e))?
				))
			},

			"workspace.registerTextDocumentContentProvider" => {
				let Scheme = Arg_Str(args, 0, method)?;

				let Disposable =
					API.workspace.RegisterTextDocumentContentProvider(&Scheme);

				Ok(self.Handle_Result(
					extension_id,

					method,

					&Scheme,

					Disposable,

					serde_json::json!({ "scheme": Scheme.clone() }),
				))
			},

			"workspace.registerFileSystemProvider" => {
				let Scheme = Arg_Str(args, 0, method)?;

				let Disposable =
					API.workspace.RegisterFileSystemProvider(&Scheme);

				Ok(self.Handle_Result(
					extension_id,

					method,

					&Scheme,

					Disposable,

					serde_json::json!({ "scheme": Scheme.clone() }),
				))
			},

			"workspace.registerNotebookSerializer" => {
				let ID = Arg_Str(args, 0, method)?;

				let Disposable = API.workspace.RegisterNotebookSerializer(&ID);

				Ok(self.Handle_Result(
					extension_id,

					method,

					&ID,

					Disposable,

					serde_json::json!({ "id": ID.clone() }),
				))
			},

			"workspace.registerTaskProvider" => {
				let Type = Arg_Str(args, 0, method)?;

				let Disposable = API.workspace.RegisterTaskProvider(&Type);

				Ok(self.Handle_Result(
					extension_id,

					method,

					&Type,

					Disposable,

					serde_json::json!({ "type": Type.clone() }),
				))
			},

			"workspace.registerTimelineProvider" => {
				let ID = Arg_Str(args, 0, method)?;

				let Disposable = API.workspace.RegisterTimelineProvider(&ID);

				Ok(self.Handle_Result(
					extension_id,

					method,

					&ID,

					Disposable,

					serde_json::json!({ "id": ID.clone() }),
				))
			},

			"workspace.registerWorkspaceTimelineProvider" => {
				let ID = Arg_Str(args, 0, method)?;

				let Disposable =
					API.workspace.RegisterWorkspaceTimelineProvider(&ID);

				Ok(self.Handle_Result(
					extension_id,

					method,

					&ID,

					Disposable,

					serde_json::json!({ "id": ID.clone() }),
				))
			},

			"workspace.createFileSystemWatcher" => {
				let Glob = Arg_Str(args, 0, method)?;

				let Disposable = API.workspace.CreateFileSystemWatcher(&Glob);

				Ok(self.Handle_Result(
					extension_id,

					method,

					&Glob,

					Disposable,

					serde_json::json!({ "glob": Glob.clone() }),
				))
			},

			"workspace.onDidChangeTextDocument" => {
				Ok(self.Event_Handle(
					extension_id,

					method,

					args,

					API.workspace.OnDidChangeTextDocument(),
				))
			},

			"workspace.onDidOpenTextDocument" => {
				Ok(self.Event_Handle(
					extension_id,

					method,

					args,

					API.workspace.OnDidOpenTextDocument(),
				))
			},

			"workspace.onDidCloseTextDocument" => {
				Ok(self.Event_Handle(
					extension_id,

					method,

					args,

					API.workspace.OnDidCloseTextDocument(),
				))
			},

			"workspace.onDidSaveTextDocument" => {
				Ok(self.Event_Handle(
					extension_id,

					method,

					args,

					API.workspace.OnDidSaveTextDocument(),
				))
			},

			"workspace.onWillSaveTextDocument" => {
				Ok(self.Event_Handle(
					extension_id,

					method,

					args,

					API.workspace.OnWillSaveTextDocument(),
				))
			},

			"workspace.onDidChangeConfiguration" => {
				Ok(self.Event_Handle(
					extension_id,

					method,

					args,

					API.workspace.OnDidChangeConfiguration(),
				))
			},

			"workspace.onDidChangeWorkspaceFolders" => {
				Ok(self.Event_Handle(
					extension_id,

					method,

					args,

					API.workspace.OnDidChangeWorkspaceFolders(),
				))
			},

			"workspace.onDidCreateFiles" => {
				Ok(self.Event_Handle(
					extension_id,

					method,

					args,

					API.workspace.OnDidCreateFiles(),
				))
			},

			"workspace.onDidDeleteFiles" => {
				Ok(self.Event_Handle(
					extension_id,

					method,

					args,

					API.workspace.OnDidDeleteFiles(),
				))
			},

			"workspace.onDidRenameFiles" => {
				Ok(self.Event_Handle(
					extension_id,

					method,

					args,

					API.workspace.OnDidRenameFiles(),
				))
			},

			"workspace.onWillCreateFiles" => {
				Ok(self.Event_Handle(
					extension_id,

					method,

					args,

					API.workspace.OnWillCreateFiles(),
				))
			},

			"workspace.onWillDeleteFiles" => {
				Ok(self.Event_Handle(
					extension_id,

					method,

					args,

					API.workspace.OnWillDeleteFiles(),
				))
			},

			"workspace.onWillRenameFiles" => {
				Ok(self.Event_Handle(
					extension_id,

					method,

					args,

					API.workspace.OnWillRenameFiles(),
				))
			},

			"workspace.onDidGrantWorkspaceTrust" => {
				Ok(self.Event_Handle(
					extension_id,

					method,

					args,

					API.workspace.OnDidGrantWorkspaceTrust(),
				))
			},

			"workspace.onDidChangeNotebookDocument" => {
				Ok(self.Event_Handle(
					extension_id,

					method,

					args,

					API.workspace.OnDidChangeNotebookDocument(),
				))
			},

			"workspace.onDidOpenNotebookDocument" => {
				Ok(self.Event_Handle(
					extension_id,

					method,

					args,

					API.workspace.OnDidOpenNotebookDocument(),
				))
			},

			"workspace.onDidCloseNotebookDocument" => {
				Ok(self.Event_Handle(
					extension_id,

					method,

					args,

					API.workspace.OnDidCloseNotebookDocument(),
				))
			},

			"workspace.onDidSaveNotebookDocument" => {
				Ok(self.Event_Handle(
					extension_id,

					method,

					args,

					API.workspace.OnDidSaveNotebookDocument(),
				))
			},

			"workspace.onWillSaveNotebookDocument" => {
				Ok(self.Event_Handle(
					extension_id,

					method,

					args,

					API.workspace.OnWillSaveNotebookDocument(),
				))
			},

			"window.showInformationMessage" => {
				Ok(serde_json::json!(
					API.window
						.ShowMessage(
							"info",

							&Arg_Str_Or(args, 0, ""),

							if args.len() > 1 {
								Some(serde_json::json!(args[1..].to_vec()))
							} else {
								None
							}
						)
						.await
						.map_err(|e| anyhow::anyhow!("{}", e))?
				))
			},

			"window.showWarningMessage" => {
				Ok(serde_json::json!(
					API.window
						.ShowMessage(
							"warning",

							&Arg_Str_Or(args, 0, ""),

							if args.len() > 1 {
								Some(serde_json::json!(args[1..].to_vec()))
							} else {
								None
							}
						)
						.await
						.map_err(|e| anyhow::anyhow!("{}", e))?
				))
			},

			"window.showErrorMessage" => {
				Ok(serde_json::json!(
					API.window
						.ShowMessage(
							"error",

							&Arg_Str_Or(args, 0, ""),

							if args.len() > 1 {
								Some(serde_json::json!(args[1..].to_vec()))
							} else {
								None
							}
						)
						.await
						.map_err(|e| anyhow::anyhow!("{}", e))?
				))
			},

			"window.showQuickPick" => {
				let Options = args.get(1).cloned();

				Ok(serde_json::json!(
					API.window
						.ShowQuickPickItems(Arg_Items(args, 0), Options)
						.await
						.map_err(|e| anyhow::anyhow!("{}", e))?
				))
			},

			"window.showInputBox" => {
				let (Prompt, Options) = match args.first() {
					Some(serde_json::Value::Object(Object)) => {
						let mut Options = Object.clone();

						let _ = Options.remove("prompt");

						(
							Object
								.get("prompt")
								.and_then(serde_json::Value::as_str)
								.unwrap_or("")
								.to_string(),

							Some(serde_json::Value::Object(Options)),
						)
					},

					_ => (Arg_Str_Or(args, 0, ""), args.get(1).cloned()),
				};

				Ok(serde_json::json!(
					API.window
						.ShowInputBoxWithOptions(Prompt, Options)
						.await
						.map_err(|e| anyhow::anyhow!("{}", e))?
				))
			},

			"window.showOpenDialog" => {
				Ok(serde_json::json!(
					API.window
						.ShowOpenDialog(Unwrap_Options(args))
						.await
						.map_err(|e| anyhow::anyhow!("{}", e))?
				))
			},

			"window.showSaveDialog" => {
				Ok(serde_json::json!(
					API.window
						.ShowSaveDialog(Unwrap_Options(args))
						.await
						.map_err(|e| anyhow::anyhow!("{}", e))?
				))
			},

			"window.showWorkspaceFolderPick" => {
				let Options =
					args.first().cloned().unwrap_or(serde_json::Value::Null);

				let Folder = API
					.window
					.ShowWorkspaceFolderPick(Options)
					.await
					.map_err(|e| anyhow::anyhow!("{}", e))?;

				if Folder.is_some() {
					Ok(serde_json::json!(Folder))
				} else {
					Ok(serde_json::json!(
						API.workspace.WorkspaceFolders().into_iter().next()
					))
				}
			},

			"window.showTextDocument" => {
				let Options = args.get(1).cloned();

				Ok(serde_json::json!(
					API.window
						.ShowTextDocumentWithOptions(
							Arg_URI(args, 0, method)?,

							Options
						)
						.await
						.map_err(|e| anyhow::anyhow!("{}", e))?
				))
			},

			"window.showNotebookDocument" => {
				Ok(serde_json::json!(
					API.window
						.ShowNotebookDocument(Arg_URI(args, 0, method)?)
						.await
						.map_err(|e| anyhow::anyhow!("{}", e))?
				))
			},

			"window.createOutputChannel" => {
				let Name = Arg_Str(args, 0, method)?;

				let Channel = API.window.CreateOutputChannel(Name.clone());

				let ChannelForDispose = Channel.clone();

				let Extra = serde_json::json!({ "name": Name.clone() });

				Ok(self.Handle_Result(
					extension_id,

					method,

					&Name,

					Disposable::WithCallback(Box::new(move || {
						ChannelForDispose.dispose();
					})),

					Extra,
				))
			},

			"window.createTerminal" => {
				let (Name, Shell) = match args.first() {
					Some(serde_json::Value::Object(Object)) => {
						(
							Object
								.get("name")
								.and_then(serde_json::Value::as_str)
								.unwrap_or("terminal")
								.to_string(),

							Object
								.get("shellPath")
								.and_then(serde_json::Value::as_str)
								.unwrap_or("")
								.to_string(),
						)
					},

					_ => {
						(
							Arg_Str_Or(args, 0, "terminal"),

							Arg_Str_Or(args, 1, ""),
						)
					},
				};

				let Disposable = API.terminal.CreateTerminal(&Name, &Shell);

				let Extra = serde_json::json!({
					"name": Name.clone(),
					"shell": Shell,
					"terminalHandle": API
					.terminal
					.LocalTerminals()
					.into_iter()
					.last()
					.unwrap_or_else(|| serde_json::json!({}))
						.get("handle")
						.cloned()
						.unwrap_or(serde_json::Value::Null),
				});

				Ok(self.Handle_Result(
					extension_id,

					method,

					&Name,

					Disposable,

					Extra,
				))
			},

			"window.createWebviewPanel" => {
				let ID = Arg_Str(args, 0, method)?;

				let Title = Arg_Str_Or(args, 1, "");

				let Disposable = API.window.CreateWebviewPanel(&ID, &Title);

				let Extra = serde_json::json!({
					"id": ID.clone(),
					"title": Title,
				});

				Ok(self.Handle_Result(
					extension_id,

					method,

					&ID,

					Disposable,

					Extra,
				))
			},

			"window.createStatusBarItem" => {
				let Alignment = args
					.first()
					.and_then(serde_json::Value::as_str)
					.map(String::from);

				let Priority = args.get(1).and_then(serde_json::Value::as_f64);

				let Item = API
					.window
					.CreateStatusBarItem(Alignment, Priority)
					.await
					.map_err(|e| anyhow::anyhow!("{}", e))?;

				let ID = Item
					.get("id")
					.and_then(serde_json::Value::as_str)
					.unwrap_or("status-bar-item")
					.to_string();

				Ok(self.Handle_Result(
					extension_id,

					method,

					&ID,

					Disposable::new(),

					Item,
				))
			},

			"window.setStatusBarMessage" => {
				let Text = Arg_Str(args, 0, method)?;

				let Target =
					format!("status-{}", Hosted::Identity::UUID::Mint());

				Ok(self.Handle_Result(
					extension_id,

					method,

					&Target,

					API.window.SetStatusBarMessage(
						&Text,

						args.get(1).and_then(serde_json::Value::as_u64),
					),

					serde_json::json!({ "text": Text }),
				))
			},

			"window.withProgress" => {
				let Options =
					args.first().cloned().unwrap_or(serde_json::Value::Null);

				let OptionsForCallback = Options.clone();

				let Reply = API
					.window
					.WithProgressAsync(Options)
					.await
					.map_err(|e| anyhow::anyhow!("{}", e))?;

				let ID = Reply
					.get("id")
					.and_then(serde_json::Value::as_str)
					.unwrap_or("progress")
					.to_string();

				let Callback = args
					.get(1)
					.and_then(serde_json::Value::as_str)
					.map(String::from)
					.or_else(|| {
						OptionsForCallback
							.get("callbackId")
							.and_then(serde_json::Value::as_str)
							.map(String::from)
					});

				if let Some(Callback) = Callback {
					let _ = self
						.Invoke_Guest(
							extension_id,

							&serde_json::json!({
								"args": {
									"options": OptionsForCallback.clone(),
									"progressId": ID.clone(),
								},
								"callback": Callback,
								"id": ID.clone(),
								"kind": "progress",
								"options": OptionsForCallback,
								"progressId": ID.clone(),
							}),
						)
						.await;
				}

				Ok(self.Handle_Result(
					extension_id,

					method,

					&ID,

					Disposable::new(),

					Reply,
				))
			},

			"window.progress.report" => {
				let ID = Arg_Str(args, 0, method)?;

				let Target = self.Resolve_Handle_ID(&ID);

				let Message = args
					.get(2)
					.and_then(serde_json::Value::as_str)
					.map(String::from);

				API.window
					.ReportProgress(
						&Target,

						args.get(1).and_then(serde_json::Value::as_f64),

						Message,
					)
					.map_err(|e| anyhow::anyhow!("{}", e))?;

				Ok(serde_json::json!({ "id": Target }))
			},

			"window.progress.end" => {
				let ID = Arg_Str(args, 0, method)?;

				let Target = self.Resolve_Handle_ID(&ID);

				API.window
					.EndProgress(&Target)
					.map_err(|e| anyhow::anyhow!("{}", e))?;

				let Handle = if self.handles.contains_key(&ID) {
					ID.clone()
				} else {
					self.Find_Handle("window.withProgress", &ID)
						.unwrap_or_else(|| ID.clone())
				};

				Ok(serde_json::json!({
					"disposed": self.DisposeHandle(&Handle),
					"id": Target,
				}))
			},

			"window.outputChannel.append"
			| "window.outputChannel.appendLine" => {
				let Handle = Arg_Str(args, 0, method)?;

				let Text = Arg_Str(args, 1, method)?;

				let Some((Kind, Name, ..)) = self.Handle_Info(&Handle) else {
					return Err(anyhow::anyhow!(
						"{}: unknown output channel handle {}",

						method,

						Handle
					));
				};

				if Kind != "window.createOutputChannel" {
					return Err(anyhow::anyhow!(
						"{}: handle {} is a {}, not an output channel",

						method,

						Handle,

						Kind
					));
				}

				let Channel = API.window.CreateOutputChannel(Name);

				if method == "window.outputChannel.appendLine" {
					Channel.AppendLine(&Text);
				} else {
					Channel.append(&Text);
				}

				Ok(serde_json::json!({
					"appended": true,
					"handle": Handle,
				}))
			},

			"window.outputChannel.show"
			| "window.outputChannel.hide"
			| "window.outputChannel.clear" => {
				let Handle = Arg_Str(args, 0, method)?;

				let Some((Kind, Name, ..)) = self.Handle_Info(&Handle) else {
					return Err(anyhow::anyhow!(
						"{}: unknown output channel handle {}",

						method,

						Handle
					));
				};

				if Kind != "window.createOutputChannel" {
					return Err(anyhow::anyhow!(
						"{}: handle {} is a {}, not an output channel",

						method,

						Handle,

						Kind
					));
				}

				let Channel = API.window.CreateOutputChannel(Name);

				match method {
					"window.outputChannel.show" => Channel.show(),

					"window.outputChannel.hide" => Channel.hide(),

					_ => Channel.clear(),
				}

				Ok(serde_json::json!({
					"handle": Handle,
					"updated": true,
				}))
			},

			"window.outputChannel.dispose"
			| "window.terminal.dispose"
			| "window.webviewPanel.dispose"
			| "window.treeView.dispose"
			| "window.quickPick.dispose"
			| "window.inputBox.dispose"
			| "window.statusBarItem.dispose"
			| "languages.diagnosticCollection.dispose"
			| "env.telemetryLogger.dispose" => {
				let Handle = Arg_Str(args, 0, method)?;

				Ok(serde_json::json!({
					"disposed": self.DisposeHandle(&Handle),
					"handle": Handle,
				}))
			},

			"window.terminal.sendText" => {
				let Handle = Arg_Str(args, 0, method)?;

				let Text = Arg_Str(args, 1, method)?;

				let Some((Kind, _, _, Data)) = self.Handle_Info(&Handle) else {
					return Err(anyhow::anyhow!(
						"{}: unknown terminal handle {}",

						method,

						Handle
					));
				};

				if Kind != "window.createTerminal" {
					return Err(anyhow::anyhow!(
						"{}: handle {} is a {}, not a terminal",

						method,

						Handle,

						Kind
					));
				}

				API.terminal
					.SendText(
						Data.get("terminalHandle")
							.and_then(serde_json::Value::as_u64)
							.unwrap_or(0) as u32,

						&Text,
					)
					.await
					.map_err(|e| anyhow::anyhow!("{}", e))?;

				let TextForState = Text.clone();

				let _ = self.Handle_State_Update(&Handle, move |State| {
					if let Some(Object) = State.as_object_mut() {
						let _ = Object.insert(
							"lastText".to_string(),

							serde_json::json!(TextForState),
						);
					}
				});

				Ok(serde_json::json!({
					"handle": Handle,
					"sent": true,
				}))
			},

			"window.terminal.show" | "window.terminal.hide" => {
				let Handle = Arg_Str(args, 0, method)?;

				let Some((Kind, _, _, Data)) = self.Handle_Info(&Handle) else {
					return Err(anyhow::anyhow!(
						"{}: unknown terminal handle {}",

						method,

						Handle
					));
				};

				if Kind != "window.createTerminal" {
					return Err(anyhow::anyhow!(
						"{}: handle {} is a {}, not a terminal",

						method,

						Handle,

						Kind
					));
				}

				let TerminalID = Data
					.get("terminalHandle")
					.and_then(serde_json::Value::as_u64)
					.unwrap_or(0) as u32;

				let Visible = method == "window.terminal.show";

				if Visible {
					let PreserveFocus = args
						.get(1)
						.and_then(serde_json::Value::as_bool)
						.unwrap_or(false);

					API.terminal
						.Show(TerminalID, PreserveFocus)
						.await
						.map_err(|e| anyhow::anyhow!("{}", e))?;
				} else {
					API.terminal
						.Hide(TerminalID)
						.await
						.map_err(|e| anyhow::anyhow!("{}", e))?;
				}

				let _ = self.Handle_State_Update(&Handle, move |State| {
					if let Some(Object) = State.as_object_mut() {
						let _ = Object.insert(
							"visible".to_string(),

							serde_json::json!(Visible),
						);
					}
				});

				Ok(serde_json::json!({
					"handle": Handle,
					"visible": Visible,
				}))
			},

			"window.webviewPanel.postMessage" => {
				let Handle = Arg_Str(args, 0, method)?;

				let Message =
					args.get(1).cloned().unwrap_or(serde_json::Value::Null);

				let Some((Kind, ViewID, ..)) = self.Handle_Info(&Handle) else {
					return Err(anyhow::anyhow!(
						"{}: unknown webview panel handle {}",

						method,

						Handle
					));
				};

				if Kind != "window.createWebviewPanel" {
					return Err(anyhow::anyhow!(
						"{}: handle {} is a {}, not a webview panel",

						method,

						Handle,

						Kind
					));
				}

				let _ = self.Handle_State_Update(&Handle, |State| {
					if let Some(Object) = State.as_object_mut() {
						let mut Messages = Object
							.get("messages")
							.and_then(serde_json::Value::as_array)
							.cloned()
							.unwrap_or_default();

						Messages.push(Message);

						let _ = Object.insert(
							"messages".to_string(),

							serde_json::json!(Messages),
						);
					}
				});

				Ok(serde_json::json!({
					"handle": Handle,
					"posted": true,
					"viewType": ViewID,
				}))
			},

			"window.webviewPanel.reveal" => {
				let Handle = Arg_Str(args, 0, method)?;

				let Some((Kind, ViewID, ..)) = self.Handle_Info(&Handle) else {
					return Err(anyhow::anyhow!(
						"{}: unknown webview panel handle {}",

						method,

						Handle
					));
				};

				if Kind != "window.createWebviewPanel" {
					return Err(anyhow::anyhow!(
						"{}: handle {} is a {}, not a webview panel",

						method,

						Handle,

						Kind
					));
				}

				let _ = self.Handle_State_Update(&Handle, |State| {
					if let Some(Object) = State.as_object_mut() {
						let _ = Object.insert(
							"revealed".to_string(),

							serde_json::json!(true),
						);
					}
				});

				Ok(serde_json::json!({
					"handle": Handle,
					"revealed": true,
					"viewType": ViewID,
				}))
			},

			"window.treeView.reveal" => {
				let Handle = Arg_Str(args, 0, method)?;

				let Element =
					args.get(1).cloned().unwrap_or(serde_json::Value::Null);

				let Some((Kind, ViewID, ..)) = self.Handle_Info(&Handle) else {
					return Err(anyhow::anyhow!(
						"{}: unknown tree view handle {}",

						method,

						Handle
					));
				};

				if Kind != "window.createTreeView" {
					return Err(anyhow::anyhow!(
						"{}: handle {} is a {}, not a tree view",

						method,

						Handle,

						Kind
					));
				}

				let _ = self.Handle_State_Update(&Handle, |State| {
					if let Some(Object) = State.as_object_mut() {
						let _ = Object.insert(
							"revealed".to_string(),

							serde_json::json!(true),
						);

						let _ = Object.insert(
							"selection".to_string(),

							serde_json::json!([Element]),
						);
					}
				});

				Ok(serde_json::json!({
					"handle": Handle,
					"revealed": true,
					"viewId": ViewID,
				}))
			},

			"window.quickPick.setItems" | "window.quickPick.setActiveItems" => {
				let Handle = Arg_Str(args, 0, method)?;

				let Items = Arg_Items(args, 1);

				let Some((Kind, ..)) = self.Handle_Info(&Handle) else {
					return Err(anyhow::anyhow!(
						"{}: unknown quick pick handle {}",

						method,

						Handle
					));
				};

				if Kind != "window.createQuickPick" {
					return Err(anyhow::anyhow!(
						"{}: handle {} is a {}, not a quick pick",

						method,

						Handle,

						Kind
					));
				}

				let Key = if method == "window.quickPick.setItems" {
					"items"
				} else {
					"activeItems"
				};

				let _ = self.Handle_State_Update(&Handle, move |State| {
					if let Some(Object) = State.as_object_mut() {
						let _ = Object
							.insert(Key.to_string(), serde_json::json!(Items));
					}
				});

				Ok(self
					.Handle_State_Get(&Handle)
					.unwrap_or_else(|| serde_json::json!({})))
			},

			"window.quickPick.show" => {
				let Handle = Arg_Str(args, 0, method)?;

				let Some((Kind, _, _, Data)) = self.Handle_Info(&Handle) else {
					return Err(anyhow::anyhow!(
						"{}: unknown quick pick handle {}",

						method,

						Handle
					));
				};

				if Kind != "window.createQuickPick" {
					return Err(anyhow::anyhow!(
						"{}: handle {} is a {}, not a quick pick",

						method,

						Handle,

						Kind
					));
				}

				let State = self
					.Handle_State_Get(&Handle)
					.unwrap_or_else(|| serde_json::json!({}));

				let Items = State
					.get("items")
					.and_then(serde_json::Value::as_array)
					.cloned()
					.unwrap_or_default();

				let Options = Data.get("options").cloned();

				let mut Selected = None;

				if !Items.is_empty() {
					Selected = API
						.window
						.ShowQuickPickItems(Items, Options)
						.await
						.map_err(|e| anyhow::anyhow!("{}", e))?;
				}

				let _ = self.Handle_State_Update(&Handle, move |State| {
					if let Some(Object) = State.as_object_mut() {
						let _ = Object.insert(
							"visible".to_string(),

							serde_json::json!(true),
						);

						if let Some(Selected) = Selected {
							let _ = Object.insert(
								"selectedItems".to_string(),

								serde_json::json!([Selected]),
							);
						}
					}
				});

				Ok(self
					.Handle_State_Get(&Handle)
					.unwrap_or_else(|| serde_json::json!({})))
			},

			"window.quickPick.hide" => {
				let Handle = Arg_Str(args, 0, method)?;

				let _ = self.Handle_State_Update(&Handle, |State| {
					if let Some(Object) = State.as_object_mut() {
						let _ = Object.insert(
							"visible".to_string(),

							serde_json::json!(false),
						);
					}
				});

				Ok(self
					.Handle_State_Get(&Handle)
					.unwrap_or_else(|| serde_json::json!({})))
			},

			"window.quickPick.accept" => {
				let Handle = Arg_Str(args, 0, method)?;

				let State = self
					.Handle_State_Get(&Handle)
					.unwrap_or_else(|| serde_json::json!({}));

				let Accepted = State
					.get("selectedItems")
					.or_else(|| State.get("activeItems"))
					.cloned()
					.unwrap_or(serde_json::Value::Null);

				let _ = self.Handle_State_Update(&Handle, |State| {
					if let Some(Object) = State.as_object_mut() {
						let _ = Object.insert(
							"visible".to_string(),

							serde_json::json!(false),
						);
					}
				});

				Ok(serde_json::json!({
					"accepted": Accepted,
					"handle": Handle,
				}))
			},

			"window.inputBox.setValue" => {
				let Handle = Arg_Str(args, 0, method)?;

				let Value = Arg_Str(args, 1, method)?;

				let _ = self.Handle_State_Update(&Handle, move |State| {
					if let Some(Object) = State.as_object_mut() {
						let _ = Object.insert(
							"value".to_string(),

							serde_json::json!(Value),
						);
					}
				});

				Ok(self
					.Handle_State_Get(&Handle)
					.unwrap_or_else(|| serde_json::json!({})))
			},

			"window.inputBox.show" => {
				let Handle = Arg_Str(args, 0, method)?;

				let State = self
					.Handle_State_Get(&Handle)
					.unwrap_or_else(|| serde_json::json!({}));

				let Prompt = State
					.get("prompt")
					.and_then(serde_json::Value::as_str)
					.unwrap_or("")
					.to_string();

				let Options = State.get("options").cloned();

				let Value = API
					.window
					.ShowInputBoxWithOptions(Prompt, Options)
					.await
					.map_err(|e| anyhow::anyhow!("{}", e))?;

				let _ = self.Handle_State_Update(&Handle, move |State| {
					if let Some(Object) = State.as_object_mut() {
						let _ = Object.insert(
							"visible".to_string(),

							serde_json::json!(true),
						);

						if let Some(Value) = Value {
							let _ = Object.insert(
								"value".to_string(),

								serde_json::json!(Value),
							);
						}
					}
				});

				Ok(self
					.Handle_State_Get(&Handle)
					.unwrap_or_else(|| serde_json::json!({})))
			},

			"window.inputBox.hide" => {
				let Handle = Arg_Str(args, 0, method)?;

				let _ = self.Handle_State_Update(&Handle, |State| {
					if let Some(Object) = State.as_object_mut() {
						let _ = Object.insert(
							"visible".to_string(),

							serde_json::json!(false),
						);
					}
				});

				Ok(self
					.Handle_State_Get(&Handle)
					.unwrap_or_else(|| serde_json::json!({})))
			},

			"window.inputBox.accept" => {
				let Handle = Arg_Str(args, 0, method)?;

				let State = self
					.Handle_State_Get(&Handle)
					.unwrap_or_else(|| serde_json::json!({}));

				let Value = State
					.get("value")
					.cloned()
					.unwrap_or(serde_json::Value::Null);

				let _ = self.Handle_State_Update(&Handle, |State| {
					if let Some(Object) = State.as_object_mut() {
						let _ = Object.insert(
							"visible".to_string(),

							serde_json::json!(false),
						);
					}
				});

				Ok(serde_json::json!({
					"handle": Handle,
					"value": Value,
				}))
			},

			"window.statusBarItem.setText" => {
				let Handle = Arg_Str(args, 0, method)?;

				let Text = Arg_Str(args, 1, method)?;

				let _ = self.Handle_State_Update(&Handle, move |State| {
					if let Some(Object) = State.as_object_mut() {
						let _ = Object.insert(
							"text".to_string(),

							serde_json::json!(Text),
						);
					}
				});

				Ok(self
					.Handle_State_Get(&Handle)
					.unwrap_or_else(|| serde_json::json!({})))
			},

			"window.statusBarItem.show" | "window.statusBarItem.hide" => {
				let Handle = Arg_Str(args, 0, method)?;

				let Visible = method == "window.statusBarItem.show";

				let _ = self.Handle_State_Update(&Handle, move |State| {
					if let Some(Object) = State.as_object_mut() {
						let _ = Object.insert(
							"visible".to_string(),

							serde_json::json!(Visible),
						);
					}
				});

				Ok(self
					.Handle_State_Get(&Handle)
					.unwrap_or_else(|| serde_json::json!({})))
			},

			"languages.diagnosticCollection.set" => {
				let Handle = Arg_Str(args, 0, method)?;

				let URI = Arg_URI(args, 1, method)?;

				let Diagnostics = Arg_Array(args, 2);

				let Some((Kind, Name, ..)) = self.Handle_Info(&Handle) else {
					return Err(anyhow::anyhow!(
						"{}: unknown diagnostic collection handle {}",

						method,

						Handle
					));
				};

				if Kind != "languages.createDiagnosticCollection" {
					return Err(anyhow::anyhow!(
						"{}: handle {} is a {}, not a diagnostic collection",

						method,

						Handle,

						Kind
					));
				}

				API.languages
					.CreateDiagnosticCollection(Some(Name))
					.SetRaw(URI, Diagnostics);

				Ok(serde_json::json!({ "handle": Handle, "updated": true }))
			},

			"languages.diagnosticCollection.delete" => {
				let Handle = Arg_Str(args, 0, method)?;

				let URI = Arg_URI(args, 1, method)?;

				let Some((Kind, Name, ..)) = self.Handle_Info(&Handle) else {
					return Err(anyhow::anyhow!(
						"{}: unknown diagnostic collection handle {}",

						method,

						Handle
					));
				};

				if Kind != "languages.createDiagnosticCollection" {
					return Err(anyhow::anyhow!(
						"{}: handle {} is a {}, not a diagnostic collection",

						method,

						Handle,

						Kind
					));
				}

				API.languages
					.CreateDiagnosticCollection(Some(Name))
					.delete(URI);

				Ok(serde_json::json!({ "handle": Handle, "updated": true }))
			},

			"languages.diagnosticCollection.clear" => {
				let Handle = Arg_Str(args, 0, method)?;

				let Some((Kind, Name, ..)) = self.Handle_Info(&Handle) else {
					return Err(anyhow::anyhow!(
						"{}: unknown diagnostic collection handle {}",

						method,

						Handle
					));
				};

				if Kind != "languages.createDiagnosticCollection" {
					return Err(anyhow::anyhow!(
						"{}: handle {} is a {}, not a diagnostic collection",

						method,

						Handle,

						Kind
					));
				}

				API.languages.CreateDiagnosticCollection(Some(Name)).clear();

				Ok(serde_json::json!({ "handle": Handle, "updated": true }))
			},

			"env.telemetryLogger.logUsage" | "env.telemetryLogger.logError" => {
				let Handle = Arg_Str(args, 0, method)?;

				let EventName = Arg_Str(args, 1, method)?;

				let Data =
					args.get(2).cloned().unwrap_or(serde_json::Value::Null);

				let Kind = if method.ends_with("logError") {
					"error"
				} else {
					"usage"
				};

				if let Ok(mut Events) = self.telemetry_events.lock() {
					Events.push(serde_json::json!({
						"data": Data,
						"eventName": EventName,
						"handle": Handle,
						"kind": Kind,
						"timestamp": Hosted::Time::Now_Millis::Fn(),
					}));
				}

				Ok(serde_json::json!({
					"handle": Handle,
					"recorded": true,
				}))
			},

			"env.telemetryLogger.entries" => {
				Ok(serde_json::json!(
					self.telemetry_events
						.lock()
						.map(|Events| (*Events).clone())
						.unwrap_or_default()
				))
			},

			"env.telemetryLogger.onDidChangeLogLevel" => {
				Ok(self.Event_Handle(
					extension_id,

					method,

					args,

					Disposable::new(),
				))
			},

			"window.activeTextEditor" => {
				Ok(serde_json::json!(
					API.window
						.ActiveTextEditorAsync()
						.await
						.map_err(|e| anyhow::anyhow!("{}", e))?
				))
			},

			"window.visibleTextEditors" => {
				Ok(serde_json::json!(
					API.window
						.VisibleTextEditorsAsync()
						.await
						.map_err(|e| anyhow::anyhow!("{}", e))?
				))
			},

			"window.state" => {
				Ok(API
					.window
					.StateAsync()
					.await
					.map_err(|e| anyhow::anyhow!("{}", e))?)
			},

			"window.activeColorTheme" => {
				Ok(API
					.window
					.ActiveColorThemeAsync()
					.await
					.map_err(|e| anyhow::anyhow!("{}", e))?)
			},

			"window.activeTerminal" => {
				Ok(serde_json::json!(
					API.terminal
						.ActiveTerminal()
						.await
						.map_err(|e| anyhow::anyhow!("{}", e))?
				))
			},

			"window.terminals" => {
				Ok(serde_json::json!(
					API.terminal
						.Terminals()
						.await
						.map_err(|e| anyhow::anyhow!("{}", e))?
				))
			},

			"window.registerWebviewViewProvider" => {
				let ID = Arg_Str(args, 0, method)?;

				let Disposable = API.window.RegisterWebviewViewProvider(&ID);

				Ok(self.Handle_Result(
					extension_id,

					method,

					&ID,

					Disposable,

					serde_json::json!({ "viewId": ID.clone() }),
				))
			},

			"window.registerWebviewPanelSerializer" => {
				let ID = Arg_Str(args, 0, method)?;

				let Disposable = API.window.RegisterWebviewPanelSerializer(&ID);

				Ok(self.Handle_Result(
					extension_id,

					method,

					&ID,

					Disposable,

					serde_json::json!({ "viewType": ID.clone() }),
				))
			},

			"window.registerUriHandler" => {
				let ID = Arg_Provider_ID(args, method);

				let Disposable = API.window.RegisterURIHandler(&ID);

				Ok(self.Handle_Result(
					extension_id,

					method,

					&ID,

					Disposable,

					serde_json::json!({}),
				))
			},

			"window.registerTreeDataProvider" => {
				let ID = Arg_Str(args, 0, method)?;

				let Disposable = API.window.RegisterTreeDataProvider(&ID);

				Ok(self.Handle_Result(
					extension_id,

					method,

					&ID,

					Disposable,

					serde_json::json!({ "viewId": ID.clone() }),
				))
			},

			"window.createTreeView" => {
				let ID = Arg_Str(args, 0, method)?;

				let Options =
					args.get(1).cloned().unwrap_or(serde_json::Value::Null);

				let Disposable =
					API.window.CreateTreeViewWithOptions(&ID, Options.clone());

				Ok(self.Handle_Result(
					extension_id,

					method,

					&ID,

					Disposable,

					serde_json::json!({
						"options": Options,
						"viewId": ID.clone(),
					}),
				))
			},

			"window.registerCustomEditorProvider" => {
				let ViewType = Arg_Str(args, 0, method)?;

				let Options = args
					.get(2)
					.or_else(|| args.get(1))
					.cloned()
					.unwrap_or(serde_json::Value::Null);

				let Disposable =
					API.window.RegisterCustomEditorProviderWithOptions(
						&ViewType,

						Options.clone(),
					);

				Ok(self.Handle_Result(
					extension_id,

					method,

					&ViewType,

					Disposable,

					serde_json::json!({
						"options": Options,
						"viewType": ViewType.clone(),
					}),
				))
			},

			"window.registerFileDecorationProvider" => {
				let ID = Arg_Provider_ID(args, method);

				let Disposable = API.window.RegisterFileDecorationProvider(&ID);

				Ok(self.Handle_Result(
					extension_id,

					method,

					&ID,

					Disposable,

					serde_json::json!({}),
				))
			},

			"window.createTextEditorDecorationType" => {
				let ID = Arg_Provider_ID(args, method);

				let Disposable = API.window.CreateTextEditorDecorationType(&ID);

				Ok(self.Handle_Result(
					extension_id,

					method,

					&ID,

					Disposable,

					serde_json::json!({}),
				))
			},

			"window.createQuickPick" => {
				let ID =
					format!("quickPick-{}", Hosted::Identity::UUID::Mint());

				Ok(self.Handle_Result(
					extension_id,

					method,

					&ID,

					API.window.CreateQuickPick(),

					serde_json::json!({ "kind": "quickPick" }),
				))
			},

			"window.createInputBox" => {
				let ID = format!("inputBox-{}", Hosted::Identity::UUID::Mint());

				Ok(self.Handle_Result(
					extension_id,

					method,

					&ID,

					API.window.CreateInputBox(),

					serde_json::json!({ "kind": "inputBox" }),
				))
			},

			"window.registerTerminalProfileProvider" => {
				let ID = Arg_Str(args, 0, method)?;

				let Disposable =
					API.terminal.RegisterTerminalProfileProvider(&ID);

				Ok(self.Handle_Result(
					extension_id,

					method,

					&ID,

					Disposable,

					serde_json::json!({}),
				))
			},

			"window.registerTerminalLinkProvider" => {
				let ID = Arg_Provider_ID(args, method);

				let Disposable = API.terminal.RegisterTerminalLinkProvider(&ID);

				Ok(self.Handle_Result(
					extension_id,

					method,

					&ID,

					Disposable,

					serde_json::json!({}),
				))
			},

			"window.onDidChangeActiveTextEditor" => {
				Ok(self.Event_Handle(
					extension_id,

					method,

					args,

					API.window.OnDidChangeActiveTextEditor(),
				))
			},

			"window.onDidChangeVisibleTextEditors" => {
				Ok(self.Event_Handle(
					extension_id,

					method,

					args,

					API.window.OnDidChangeVisibleTextEditors(),
				))
			},

			"window.onDidChangeTextEditorSelection" => {
				Ok(self.Event_Handle(
					extension_id,

					method,

					args,

					API.window.OnDidChangeTextEditorSelection(),
				))
			},

			"window.onDidChangeActiveColorTheme" => {
				Ok(self.Event_Handle(
					extension_id,

					method,

					args,

					API.window.OnDidChangeActiveColorTheme(),
				))
			},

			"window.onDidOpenTerminal" => {
				Ok(self.Event_Handle(
					extension_id,

					method,

					args,

					API.window.OnDidOpenTerminal(),
				))
			},

			"window.onDidCloseTerminal" => {
				Ok(self.Event_Handle(
					extension_id,

					method,

					args,

					API.window.OnDidCloseTerminal(),
				))
			},

			"window.onDidChangeActiveTerminal" => {
				Ok(self.Event_Handle(
					extension_id,

					method,

					args,

					API.window.OnDidChangeActiveTerminal(),
				))
			},

			"window.onDidChangeTerminalState" => {
				Ok(self.Event_Handle(
					extension_id,

					method,

					args,

					API.window.OnDidChangeTerminalState(),
				))
			},

			"window.onDidChangeTerminalShellIntegration" => {
				Ok(self.Event_Handle(
					extension_id,

					method,

					args,

					API.window.OnDidChangeTerminalShellIntegration(),
				))
			},

			"window.onDidStartTerminalShellExecution" => {
				Ok(self.Event_Handle(
					extension_id,

					method,

					args,

					API.window.OnDidStartTerminalShellExecution(),
				))
			},

			"window.onDidEndTerminalShellExecution" => {
				Ok(self.Event_Handle(
					extension_id,

					method,

					args,

					API.window.OnDidEndTerminalShellExecution(),
				))
			},

			"window.onDidChangeTextEditorVisibleRanges" => {
				Ok(self.Event_Handle(
					extension_id,

					method,

					args,

					API.window.OnDidChangeTextEditorVisibleRanges(),
				))
			},

			"window.onDidChangeTextEditorOptions" => {
				Ok(self.Event_Handle(
					extension_id,

					method,

					args,

					API.window.OnDidChangeTextEditorOptions(),
				))
			},

			"window.onDidChangeTextEditorViewColumn" => {
				Ok(self.Event_Handle(
					extension_id,

					method,

					args,

					API.window.OnDidChangeTextEditorViewColumn(),
				))
			},

			"window.onDidChangeWindowState" => {
				Ok(self.Event_Handle(
					extension_id,

					method,

					args,

					API.window.OnDidChangeWindowState(),
				))
			},

			"window.onDidChangeActiveNotebookEditor" => {
				Ok(self.Event_Handle(
					extension_id,

					method,

					args,

					API.window.OnDidChangeActiveNotebookEditor(),
				))
			},

			"window.onDidChangeVisibleNotebookEditors" => {
				Ok(self.Event_Handle(
					extension_id,

					method,

					args,

					API.window.OnDidChangeVisibleNotebookEditors(),
				))
			},

			"window.onDidChangeNotebookEditorSelection" => {
				Ok(self.Event_Handle(
					extension_id,

					method,

					args,

					API.window.OnDidChangeNotebookEditorSelection(),
				))
			},

			"window.onDidChangeNotebookEditorVisibleRanges" => {
				Ok(self.Event_Handle(
					extension_id,

					method,

					args,

					API.window.OnDidChangeNotebookEditorVisibleRanges(),
				))
			},

			"languages.getLanguages" => {
				Ok(serde_json::json!(API.languages.GetLanguagesAsync().await))
			},

			"languages.match" => {
				let Selector = Arg_Selector(args, 0);

				let (URI, Language) = Arg_Document(args, 1);

				Ok(serde_json::json!(
					API.languages.Match(&Selector, &URI, &Language)
				))
			},

			"languages.createDiagnosticCollection" => {
				let Name = args
					.first()
					.and_then(serde_json::Value::as_str)
					.map(String::from);

				let Collection =
					API.languages.CreateDiagnosticCollection(Name.clone());

				let CollectionForDispose = Collection.clone();

				let Disposable =
					Disposable::WithCallback(Box::new(move || {
						CollectionForDispose.dispose();
					}));

				let Target = Name.clone().unwrap_or_else(|| {
					format!("diagnostics-{}", Hosted::Identity::UUID::Mint())
				});

				Ok(self.Handle_Result(
					extension_id,

					method,

					&Target,

					Disposable,

					serde_json::json!({ "name": Name }),
				))
			},

			"languages.setLanguageConfiguration" => {
				let Language = Arg_Str(args, 0, method)?;

				let Disposable =
					API.languages.SetLanguageConfiguration(Language.clone());

				Ok(self.Handle_Result(
					extension_id,

					method,

					&Language,

					Disposable,

					serde_json::json!({ "language": Language.clone() }),
				))
			},

			"languages.setTextDocumentLanguage" => {
				let URI = Arg_URI(args, 0, method)?;

				API.languages
					.SetTextDocumentLanguage(&URI, &Arg_Str(args, 1, method)?)
					.map_err(|e| anyhow::anyhow!("{}", e))?;

				Ok(serde_json::json!(true))
			},

			"languages.createLanguageStatusItem" => {
				let ID = Arg_Str(args, 0, method)?;

				let Selector = Arg_Selector(args, 1);

				let Disposable =
					API.languages.CreateLanguageStatusItem(&ID, &Selector);

				Ok(self.Handle_Result(
					extension_id,

					method,

					&ID,

					Disposable,

					serde_json::json!({}),
				))
			},

			"languages.onDidChangeDiagnostics" => {
				Ok(self.Event_Handle(
					extension_id,

					method,

					args,

					API.languages.OnDidChangeDiagnostics(),
				))
			},

			"languages.registerCompletionItemProvider" => {
				let Selector = Arg_Selector(args, 0);

				let mut TriggerCharacters = Vec::new();

				for Index in 2..args.len() {
					TriggerCharacters.extend(Arg_Strings(args, Index));
				}

				Ok(self.Provider_Handle(
					extension_id,

					method,

					args,

					API.languages
						.RegisterCompletionItemProvider(
							Selector,

							EmptyCompletionProvider,

							Some(TriggerCharacters),
						)
						.await
						.map_err(|e| anyhow::anyhow!("{}", e))?,
				))
			},

			"languages.registerHoverProvider" => {
				let Disposable =
					API.languages.RegisterHoverProvider(Arg_Selector(args, 0));

				Ok(self.Provider_Handle(extension_id, method, args, Disposable))
			},

			"languages.registerDefinitionProvider" => {
				let Disposable = API
					.languages
					.RegisterDefinitionProvider(Arg_Selector(args, 0));

				Ok(self.Provider_Handle(extension_id, method, args, Disposable))
			},

			"languages.registerReferenceProvider" => {
				let Disposable = API
					.languages
					.RegisterReferenceProvider(Arg_Selector(args, 0));

				Ok(self.Provider_Handle(extension_id, method, args, Disposable))
			},

			"languages.registerCodeActionsProvider" => {
				let Disposable = API
					.languages
					.RegisterCodeActionsProvider(Arg_Selector(args, 0));

				Ok(self.Provider_Handle(extension_id, method, args, Disposable))
			},

			"languages.registerDocumentHighlightProvider" => {
				let Disposable = API
					.languages
					.RegisterDocumentHighlightProvider(Arg_Selector(args, 0));

				Ok(self.Provider_Handle(extension_id, method, args, Disposable))
			},

			"languages.registerDocumentSymbolProvider" => {
				let Disposable = API
					.languages
					.RegisterDocumentSymbolProvider(Arg_Selector(args, 0));

				Ok(self.Provider_Handle(extension_id, method, args, Disposable))
			},

			"languages.registerWorkspaceSymbolProvider" => {
				Ok(self.Provider_Handle(
					extension_id,

					method,

					args,

					API.languages.RegisterWorkspaceSymbolProvider(),
				))
			},

			"languages.registerRenameProvider" => {
				let Disposable =
					API.languages.RegisterRenameProvider(Arg_Selector(args, 0));

				Ok(self.Provider_Handle(extension_id, method, args, Disposable))
			},

			"languages.registerDocumentFormattingEditProvider" => {
				let Disposable =
					API.languages.RegisterDocumentFormattingEditProvider(
						Arg_Selector(args, 0),
					);

				Ok(self.Provider_Handle(extension_id, method, args, Disposable))
			},

			"languages.registerDocumentRangeFormattingEditProvider" => {
				let Disposable =
					API.languages.RegisterDocumentRangeFormattingEditProvider(
						Arg_Selector(args, 0),
					);

				Ok(self.Provider_Handle(extension_id, method, args, Disposable))
			},

			"languages.registerOnTypeFormattingEditProvider" => {
				let mut TriggerCharacters = Vec::new();

				for Index in 2..args.len() {
					TriggerCharacters.extend(Arg_Strings(args, Index));
				}

				let Disposable =
					API.languages.RegisterOnTypeFormattingEditProvider(
						Arg_Selector(args, 0),

						TriggerCharacters,
					);

				Ok(self.Provider_Handle(extension_id, method, args, Disposable))
			},

			"languages.registerSignatureHelpProvider" => {
				let Disposable = API
					.languages
					.RegisterSignatureHelpProvider(Arg_Selector(args, 0));

				Ok(self.Provider_Handle(extension_id, method, args, Disposable))
			},

			"languages.registerCodeLensProvider" => {
				let Disposable = API
					.languages
					.RegisterCodeLensProvider(Arg_Selector(args, 0));

				Ok(self.Provider_Handle(extension_id, method, args, Disposable))
			},

			"languages.registerFoldingRangeProvider" => {
				let Disposable = API
					.languages
					.RegisterFoldingRangeProvider(Arg_Selector(args, 0));

				Ok(self.Provider_Handle(extension_id, method, args, Disposable))
			},

			"languages.registerSelectionRangeProvider" => {
				let Disposable = API
					.languages
					.RegisterSelectionRangeProvider(Arg_Selector(args, 0));

				Ok(self.Provider_Handle(extension_id, method, args, Disposable))
			},

			"languages.registerDocumentSemanticTokensProvider" => {
				let Disposable =
					API.languages.RegisterDocumentSemanticTokensProvider(
						Arg_Selector(args, 0),
					);

				Ok(self.Provider_Handle(extension_id, method, args, Disposable))
			},

			"languages.registerDocumentRangeSemanticTokensProvider" => {
				let Disposable =
					API.languages.RegisterDocumentRangeSemanticTokensProvider(
						Arg_Selector(args, 0),
					);

				Ok(self.Provider_Handle(extension_id, method, args, Disposable))
			},

			"languages.registerInlayHintsProvider" => {
				let Disposable = API
					.languages
					.RegisterInlayHintsProvider(Arg_Selector(args, 0));

				Ok(self.Provider_Handle(extension_id, method, args, Disposable))
			},

			"languages.registerTypeHierarchyProvider" => {
				let Disposable = API
					.languages
					.RegisterTypeHierarchyProvider(Arg_Selector(args, 0));

				Ok(self.Provider_Handle(extension_id, method, args, Disposable))
			},

			"languages.registerCallHierarchyProvider" => {
				let Disposable = API
					.languages
					.RegisterCallHierarchyProvider(Arg_Selector(args, 0));

				Ok(self.Provider_Handle(extension_id, method, args, Disposable))
			},

			"languages.registerLinkedEditingRangeProvider" => {
				let Disposable = API
					.languages
					.RegisterLinkedEditingRangeProvider(Arg_Selector(args, 0));

				Ok(self.Provider_Handle(extension_id, method, args, Disposable))
			},

			"languages.registerDeclarationProvider" => {
				let Disposable = API
					.languages
					.RegisterDeclarationProvider(Arg_Selector(args, 0));

				Ok(self.Provider_Handle(extension_id, method, args, Disposable))
			},

			"languages.registerImplementationProvider" => {
				let Disposable = API
					.languages
					.RegisterImplementationProvider(Arg_Selector(args, 0));

				Ok(self.Provider_Handle(extension_id, method, args, Disposable))
			},

			"languages.registerTypeDefinitionProvider" => {
				let Disposable = API
					.languages
					.RegisterTypeDefinitionProvider(Arg_Selector(args, 0));

				Ok(self.Provider_Handle(extension_id, method, args, Disposable))
			},

			"languages.registerDocumentLinkProvider" => {
				let Disposable = API
					.languages
					.RegisterDocumentLinkProvider(Arg_Selector(args, 0));

				Ok(self.Provider_Handle(extension_id, method, args, Disposable))
			},

			"languages.registerColorProvider" => {
				let Disposable =
					API.languages.RegisterColorProvider(Arg_Selector(args, 0));

				Ok(self.Provider_Handle(extension_id, method, args, Disposable))
			},

			"languages.registerDocumentDropEditProvider" => {
				let Disposable = API
					.languages
					.RegisterDocumentDropEditProvider(Arg_Selector(args, 0));

				Ok(self.Provider_Handle(extension_id, method, args, Disposable))
			},

			"languages.registerDocumentPasteEditProvider" => {
				let Disposable = API
					.languages
					.RegisterDocumentPasteEditProvider(Arg_Selector(args, 0));

				Ok(self.Provider_Handle(extension_id, method, args, Disposable))
			},

			"languages.registerEvaluatableExpressionProvider" => {
				let Disposable =
					API.languages.RegisterEvaluatableExpressionProvider(
						Arg_Selector(args, 0),
					);

				Ok(self.Provider_Handle(extension_id, method, args, Disposable))
			},

			"languages.registerInlineValuesProvider" => {
				let Disposable = API
					.languages
					.RegisterInlineValuesProvider(Arg_Selector(args, 0));

				Ok(self.Provider_Handle(extension_id, method, args, Disposable))
			},

			"languages.registerInlineCompletionItemProvider" => {
				let Disposable =
					API.languages.RegisterInlineCompletionItemProvider(
						Arg_Selector(args, 0),
					);

				Ok(self.Provider_Handle(extension_id, method, args, Disposable))
			},

			"languages.registerMultiDocumentHighlightProvider" => {
				let Disposable =
					API.languages.RegisterMultiDocumentHighlightProvider(
						Arg_Selector(args, 0),
					);

				Ok(self.Provider_Handle(extension_id, method, args, Disposable))
			},

			"languages.registerNewSymbolNamesProvider" => {
				let Disposable = API
					.languages
					.RegisterNewSymbolNamesProvider(Arg_Selector(args, 0));

				Ok(self.Provider_Handle(extension_id, method, args, Disposable))
			},

			"languages.registerStructuralDiffProvider" => {
				let Disposable = API
					.languages
					.RegisterStructuralDiffProvider(Arg_Selector(args, 0));

				Ok(self.Provider_Handle(extension_id, method, args, Disposable))
			},

			"tasks.registerTaskProvider" => {
				let Type = Arg_Str(args, 0, method)?;

				let Disposable = API.tasks.RegisterTaskProvider(&Type);

				Ok(self.Handle_Result(
					extension_id,

					method,

					&Type,

					Disposable,

					serde_json::json!({ "type": Type.clone() }),
				))
			},

			"tasks.executeTask" => {
				API.tasks
					.ExecuteTask(
						args.first()
							.cloned()
							.unwrap_or(serde_json::Value::Null),
					)
					.map_err(|e| anyhow::anyhow!("{}", e))?;

				Ok(serde_json::json!(true))
			},

			"tasks.fetchTasks" => {
				Ok(serde_json::json!(
					API.tasks
						.FetchTasks(args.first().cloned())
						.await
						.map_err(|e| anyhow::anyhow!("{}", e))?
				))
			},

			"tasks.taskExecutions" => {
				Ok(serde_json::json!(
					API.tasks
						.TaskExecutions()
						.await
						.map_err(|e| anyhow::anyhow!("{}", e))?
				))
			},

			"tasks.onDidStartTask" => {
				Ok(self.Event_Handle(
					extension_id,

					method,

					args,

					API.tasks.OnDidStartTask(),
				))
			},

			"tasks.onDidEndTask" => {
				Ok(self.Event_Handle(
					extension_id,

					method,

					args,

					API.tasks.OnDidEndTask(),
				))
			},

			"tasks.onDidStartTaskProcess" => {
				Ok(self.Event_Handle(
					extension_id,

					method,

					args,

					API.tasks.OnDidStartTaskProcess(),
				))
			},

			"tasks.onDidEndTaskProcess" => {
				Ok(self.Event_Handle(
					extension_id,

					method,

					args,

					API.tasks.OnDidEndTaskProcess(),
				))
			},

			"debug.registerDebugConfigurationProvider" => {
				let Type = Arg_Str(args, 0, method)?;

				let Disposable =
					API.debug.RegisterDebugConfigurationProvider(&Type);

				Ok(self.Handle_Result(
					extension_id,

					method,

					&Type,

					Disposable,

					serde_json::json!({ "type": Type.clone() }),
				))
			},

			"debug.registerDebugAdapterDescriptorFactory" => {
				let Type = Arg_Str(args, 0, method)?;

				let Disposable =
					API.debug.RegisterDebugAdapterDescriptorFactory(&Type);

				Ok(self.Handle_Result(
					extension_id,

					method,

					&Type,

					Disposable,

					serde_json::json!({ "type": Type.clone() }),
				))
			},

			"debug.registerDebugAdapterTrackerFactory" => {
				let Type = Arg_Str(args, 0, method)?;

				let Disposable =
					API.debug.RegisterDebugAdapterTrackerFactory(&Type);

				Ok(self.Handle_Result(
					extension_id,

					method,

					&Type,

					Disposable,

					serde_json::json!({ "type": Type.clone() }),
				))
			},

			"debug.startDebugging" => {
				API.debug
					.StartDebugging(
						args.first()
							.cloned()
							.unwrap_or(serde_json::Value::Null),
					)
					.map_err(|e| anyhow::anyhow!("{}", e))?;

				Ok(serde_json::json!(true))
			},

			"debug.stopDebugging" => {
				API.debug
					.StopDebugging()
					.map_err(|e| anyhow::anyhow!("{}", e))?;

				Ok(serde_json::json!(true))
			},

			"debug.activeDebugSession" => {
				Ok(serde_json::json!(
					API.debug
						.ActiveDebugSession()
						.await
						.map_err(|e| anyhow::anyhow!("{}", e))?
				))
			},

			"debug.activeDebugConsole" => {
				Ok(serde_json::json!(
					API.debug
						.ActiveDebugConsole()
						.await
						.map_err(|e| anyhow::anyhow!("{}", e))?
				))
			},

			"debug.activeStackItem" => {
				Ok(serde_json::json!(
					API.debug
						.ActiveStackItem()
						.await
						.map_err(|e| anyhow::anyhow!("{}", e))?
				))
			},

			"debug.breakpoints" => {
				Ok(serde_json::json!(
					API.debug
						.Breakpoints()
						.await
						.map_err(|e| anyhow::anyhow!("{}", e))?
				))
			},

			"debug.addBreakpoints" => {
				API.debug
					.AddBreakpoints(Arg_Array(args, 0))
					.map_err(|e| anyhow::anyhow!("{}", e))?;

				Ok(serde_json::json!(true))
			},

			"debug.removeBreakpoints" => {
				API.debug
					.RemoveBreakpoints(Arg_Array(args, 0))
					.map_err(|e| anyhow::anyhow!("{}", e))?;

				Ok(serde_json::json!(true))
			},

			"debug.asDebugSourceUri" => {
				Ok(serde_json::json!(
					API.debug
						.AsDebugSourceURI(
							args.first()
								.cloned()
								.unwrap_or(serde_json::Value::Null)
						)
						.await
						.map_err(|e| anyhow::anyhow!("{}", e))?
				))
			},

			"debug.onDidStartDebugSession" => {
				Ok(self.Event_Handle(
					extension_id,

					method,

					args,

					API.debug.OnDidStartDebugSession(),
				))
			},

			"debug.onDidTerminateDebugSession" => {
				Ok(self.Event_Handle(
					extension_id,

					method,

					args,

					API.debug.OnDidTerminateDebugSession(),
				))
			},

			"debug.onDidChangeBreakpoints" => {
				Ok(self.Event_Handle(
					extension_id,

					method,

					args,

					API.debug.OnDidChangeBreakpoints(),
				))
			},

			"debug.onDidChangeActiveDebugSession" => {
				Ok(self.Event_Handle(
					extension_id,

					method,

					args,

					API.debug.OnDidChangeActiveDebugSession(),
				))
			},

			"debug.onDidChangeActiveStackItem" => {
				Ok(self.Event_Handle(
					extension_id,

					method,

					args,

					API.debug.OnDidChangeActiveStackItem(),
				))
			},

			"debug.onDidReceiveDebugSessionCustomEvent" => {
				Ok(self.Event_Handle(
					extension_id,

					method,

					args,

					API.debug.OnDidReceiveDebugSessionCustomEvent(),
				))
			},

			"scm.createSourceControl" => {
				let ID = Arg_Str(args, 0, method)?;

				let Label = Arg_Str_Or(args, 1, "");

				let Disposable = API.scm.RegisterSourceControl(&ID, &Label);

				Ok(self.Handle_Result(
					extension_id,

					method,

					&ID,

					Disposable,

					serde_json::json!({ "id": ID.clone(), "label": Label }),
				))
			},

			"scm.inputBox" => {
				let ID = Arg_Str(args, 0, method)?;

				let Disposable = API.scm.InputBox(&ID);

				Ok(self.Handle_Result(
					extension_id,

					method,

					&ID,

					Disposable,

					serde_json::json!({ "id": ID.clone() }),
				))
			},

			"comments.createCommentController" => {
				let ID = Arg_Str(args, 0, method)?;

				let Label = Arg_Str_Or(args, 1, "");

				let Disposable =
					API.comments.CreateCommentController(&ID, &Label);

				Ok(self.Handle_Result(
					extension_id,

					method,

					&ID,

					Disposable,

					serde_json::json!({ "id": ID.clone(), "label": Label }),
				))
			},

			"notebooks.registerNotebookSerializer" => {
				let ID = Arg_Str(args, 0, method)?;

				let Label = Arg_Str_Or(args, 1, "");

				let Disposable =
					API.notebooks.RegisterNotebookSerializer(&ID, &Label);

				Ok(self.Handle_Result(
					extension_id,

					method,

					&ID,

					Disposable,

					serde_json::json!({ "id": ID.clone(), "label": Label }),
				))
			},

			"notebooks.createNotebookController" => {
				let ID = Arg_Str(args, 0, method)?;

				let Label = Arg_Str_Or(args, 1, "");

				let Disposable =
					API.notebooks.CreateNotebookController(&ID, &Label);

				Ok(self.Handle_Result(
					extension_id,

					method,

					&ID,

					Disposable,

					serde_json::json!({ "id": ID.clone(), "label": Label }),
				))
			},

			"notebooks.createRendererMessaging" => {
				let ID = Arg_Str(args, 0, method)?;

				let Disposable = API.notebooks.CreateRendererMessaging(&ID);

				Ok(self.Handle_Result(
					extension_id,

					method,

					&ID,

					Disposable,

					serde_json::json!({ "id": ID.clone() }),
				))
			},

			"notebooks.registerNotebookCellStatusBarItemProvider" => {
				let ID = Arg_Str(args, 0, method)?;

				let Disposable = API
					.notebooks
					.RegisterNotebookCellStatusBarItemProvider(&ID);

				Ok(self.Handle_Result(
					extension_id,

					method,

					&ID,

					Disposable,

					serde_json::json!({ "id": ID.clone() }),
				))
			},

			"notebooks.createNotebookControllerDetectionTask" => {
				let ID = Arg_Str(args, 0, method)?;

				let Disposable =
					API.notebooks.CreateNotebookControllerDetectionTask(&ID);

				Ok(self.Handle_Result(
					extension_id,

					method,

					&ID,

					Disposable,

					serde_json::json!({ "id": ID.clone() }),
				))
			},

			"notebooks.registerKernelSourceActionProvider" => {
				let ID = Arg_Str(args, 0, method)?;

				let Disposable =
					API.notebooks.RegisterKernelSourceActionProvider(&ID);

				Ok(self.Handle_Result(
					extension_id,

					method,

					&ID,

					Disposable,

					serde_json::json!({ "id": ID.clone() }),
				))
			},

			"lm.selectChatModels" => {
				Ok(serde_json::json!(
					API.lm
						.SelectChatModels(
							args.first()
								.cloned()
								.unwrap_or(serde_json::Value::Null)
						)
						.await
						.map_err(|e| anyhow::anyhow!("{}", e))?
				))
			},

			"lm.tools" => {
				Ok(serde_json::json!(
					API.lm
						.Tools()
						.await
						.map_err(|e| anyhow::anyhow!("{}", e))?
				))
			},

			"lm.invokeTool" => {
				let Name = Arg_Str(args, 0, method)?;

				let Input =
					args.get(1).cloned().unwrap_or(serde_json::Value::Null);

				Ok(API
					.lm
					.InvokeTool(&Name, Input)
					.await
					.map_err(|e| anyhow::anyhow!("{}", e))?)
			},

			"lm.onDidChangeChatModels" => {
				Ok(self.Event_Handle(
					extension_id,

					method,

					args,

					API.lm.OnDidChangeChatModels(),
				))
			},

			"lm.registerTool" => {
				let Name = Arg_Str(args, 0, method)?;

				let Disposable = API.lm.RegisterTool(&Name);

				Ok(self.Handle_Result(
					extension_id,

					method,

					&Name,

					Disposable,

					serde_json::json!({ "name": Name.clone() }),
				))
			},

			"lm.registerMcpServerDefinitionProvider" => {
				let ID = Arg_Str(args, 0, method)?;

				let Disposable =
					API.lm.RegisterMCPServerDefinitionProvider(&ID);

				Ok(self.Handle_Result(
					extension_id,

					method,

					&ID,

					Disposable,

					serde_json::json!({ "id": ID.clone() }),
				))
			},

			"lm.registerLanguageModelChatProvider" => {
				let ID = Arg_Str(args, 0, method)?;

				let Label = Arg_Str_Or(args, 1, "");

				let Disposable = API.lm.RegisterChatModelProvider(&ID, &Label);

				Ok(self.Handle_Result(
					extension_id,

					method,

					&ID,

					Disposable,

					serde_json::json!({ "id": ID.clone(), "label": Label }),
				))
			},

			"lm.computeEmbeddings" => {
				let Input =
					args.first().cloned().unwrap_or(serde_json::Value::Null);

				Ok(API
					.lm
					.ComputeEmbeddings(Input)
					.await
					.map_err(|e| anyhow::anyhow!("{}", e))?)
			},

			"lm.embeddingModels" => {
				Ok(serde_json::json!(
					API.lm
						.EmbeddingModels()
						.await
						.map_err(|e| anyhow::anyhow!("{}", e))?
				))
			},

			"lm.registerEmbeddingsProvider" => {
				let ID = Arg_Str(args, 0, method)?;

				let Disposable = API.lm.RegisterEmbeddingsProvider(&ID);

				Ok(self.Handle_Result(
					extension_id,

					method,

					&ID,

					Disposable,

					serde_json::json!({ "id": ID.clone() }),
				))
			},

			"lm.registerToolDefinition" => {
				let Name = Arg_Str(args, 0, method)?;

				let Disposable = API.lm.RegisterToolDefinition(&Name);

				Ok(self.Handle_Result(
					extension_id,

					method,

					&Name,

					Disposable,

					serde_json::json!({ "name": Name.clone() }),
				))
			},

			"lm.fileIsIgnored" => {
				Ok(serde_json::json!(
					API.lm
						.FileIsIgnored(&Arg_URI(args, 0, method)?)
						.await
						.map_err(|e| anyhow::anyhow!("{}", e))?
				))
			},

			"lm.registerIgnoredFileProvider" => {
				let ID = Arg_Str(args, 0, method)?;

				let Disposable = API.lm.RegisterIgnoredFileProvider(&ID);

				Ok(self.Handle_Result(
					extension_id,

					method,

					&ID,

					Disposable,

					serde_json::json!({ "id": ID.clone() }),
				))
			},

			"lm.mcpServerDefinitions" => {
				Ok(serde_json::json!(
					API.lm
						.MCPServerDefinitions()
						.await
						.map_err(|e| anyhow::anyhow!("{}", e))?
				))
			},

			"lm.onDidChangeMcpServerDefinitions" => {
				Ok(self.Event_Handle(
					extension_id,

					method,

					args,

					API.lm.OnDidChangeMCPServerDefinitions(),
				))
			},

			"lm.onDidChangeEmbeddingModels" => {
				Ok(self.Event_Handle(
					extension_id,

					method,

					args,

					API.lm.OnDidChangeEmbeddingModels(),
				))
			},

			"lm.onDidChangeChatRequestTools" => {
				Ok(self.Event_Handle(
					extension_id,

					method,

					args,

					API.lm.OnDidChangeChatRequestTools(),
				))
			},

			"authentication.getSession" => {
				Ok(serde_json::json!(
					API.authentication
						.GetSession(
							&Arg_Str(args, 0, method)?,

							Arg_Strings(args, 1)
						)
						.await
						.map_err(|e| anyhow::anyhow!("{}", e))?
				))
			},

			"authentication.getAccounts" => {
				Ok(serde_json::json!(
					API.authentication
						.GetAccounts(&Arg_Str(args, 0, method)?)
						.await
						.map_err(|e| anyhow::anyhow!("{}", e))?
				))
			},

			"authentication.onDidChangeSessions" => {
				let ProviderID = Arg_Str(args, 0, method)?;

				Ok(self.Event_Handle(
					extension_id,

					method,

					args,

					API.authentication.OnDidChangeSessions(&ProviderID),
				))
			},

			"authentication.registerAuthenticationProvider" => {
				let ID = Arg_Str(args, 0, method)?;

				let Label = Arg_Str_Or(args, 1, "");

				let Disposable = API
					.authentication
					.RegisterAuthenticationProvider(&ID, &Label);

				Ok(self.Handle_Result(
					extension_id,

					method,

					&ID,

					Disposable,

					serde_json::json!({ "id": ID.clone(), "label": Label }),
				))
			},

			"tests.createTestController" => {
				let ID = Arg_Str(args, 0, method)?;

				let Label = Arg_Str_Or(args, 1, "");

				let Disposable = API.tests.CreateTestController(&ID, &Label);

				Ok(self.Handle_Result(
					extension_id,

					method,

					&ID,

					Disposable,

					serde_json::json!({ "id": ID.clone(), "label": Label }),
				))
			},

			"chat.createChatParticipant" => {
				let ID = Arg_Str(args, 0, method)?;

				let Label = Arg_Str_Or(args, 1, "");

				let Disposable = API.chat.CreateChatParticipant(&ID, &Label);

				Ok(self.Handle_Result(
					extension_id,

					method,

					&ID,

					Disposable,

					serde_json::json!({ "id": ID.clone(), "label": Label }),
				))
			},

			"l10n.t" => {
				Ok(serde_json::json!(API.l10n.T(
					&Arg_Str(args, 0, method)?,

					&(if args.len() > 1 {
						args[1..].to_vec()
					} else {
						Vec::new()
					})
				)))
			},

			"l10n.bundle" => Ok(API.l10n.Bundle()),

			"l10n.uri" => Ok(serde_json::json!(API.l10n.URI())),

			_ => {
				Err(anyhow::anyhow!(
					"Built-in API method is not dispatched: {}",

					method
				))
			},
		}
	}
}

use std::sync::Arc;

use anyhow::Result;

use base64::Engine;

use serde::{Deserialize, Serialize};

use tokio::sync::RwLock;

use crate::{
	API::{
		Types::{
			Completion::CompletionItem::CompletionCompletionItem as CompletionItem,
			Document::TextDocumentIdentifier::DocumentTextDocumentIdentifier as TextDocumentIdentifier,
			Geometry::Position::GeometryPosition as Position,
		},
		VSCode::{
			Contract::{
				Disposable::ContractDisposable as Disposable,
				DocumentSelector::ContractDocumentSelector as DocumentSelector,
			},
			ExtensionSurface::VSCodeAPI::ExtensionSurfaceVSCodeAPI as VSCodeAPI,
			LanguageSurface::CompletionItemProvider::{
				CompletionContext::CompletionItemProviderCompletionContext as CompletionContext,
				CompletionItemProvider::CompletionItemProviderCompletionItemProvider as CompletionItemProviderTrait,
			},
			WorkspaceSurface::Workspace::WorkspaceFolder::WorkspaceWorkspaceFolder as WorkspaceFolder,
		},
	},
	Host::Runtime::APIBridge::{
		APIBridgeImpl::APIBridgeAPIBridgeImpl,
		Arguments::{
			Bytes::Arg_Bytes::Fn as Arg_Bytes,
			Document::{
				Arg_Array::Fn as Arg_Array,
				Arg_Document::Fn as Arg_Document,
				Arg_Handles::Fn as Arg_Handles,
				Arg_Items::Fn as Arg_Items,
				Arg_Selector::Fn as Arg_Selector,
				Unwrap_Options::Fn as Unwrap_Options,
			},
			Provider::Arg_Provider_ID::Fn as Arg_Provider_ID,
			Scalar::{
				Arg_Str::Fn as Arg_Str,
				Arg_Str_Or::Fn as Arg_Str_Or,
				Arg_Stringish::Fn as Arg_Stringish,
				Arg_Strings::Fn as Arg_Strings,
				Arg_URI::Fn as Arg_URI,
			},
		},
		Session::{
			EmptyCompletionProvider::SessionEmptyCompletionProvider as EmptyCompletionProvider,
			Selection::SessionSelection as Selection,
		},
	},
	Transport::Strategy::Transport::StrategyTransport as Transport,
	WASM::Bridge::EventDispatcher::{
		EventDispatchResult::EventDispatcherEventDispatchResult as EventDispatchResult,
		BridgeEventDispatcher as GuestEventDispatcher,
	},
	dev_log,
};
