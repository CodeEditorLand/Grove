//! # Host::Runtime::APIBridge::APIBridgeImpl::Methods::Dispatch::DispatchBuiltin: Dispatch one built-in method through the shared facade
//!
//! ## Contract
//!
//! - Dispatch one built-in method through the shared facade.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {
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
			let ID = Arg_Provider_Id(args, method);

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

			"env.machineId" => Ok(serde_json::json!(API.env.MachineId())),

			"env.sessionId" => Ok(serde_json::json!(API.env.SessionId())),

			"env.remoteName" => Ok(serde_json::json!(API.env.RemoteName())),

			"env.shell" => Ok(serde_json::json!(API.env.Shell())),

			"env.uiKind" => Ok(serde_json::json!(API.env.UiKind())),

			"env.uriScheme" => Ok(serde_json::json!(API.env.UriScheme())),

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
				let Name = Arg_Str(args, 0, method)?;

				Ok(serde_json::json!(API.env.GetEnvVar(Name)))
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
					uuid::Uuid::new_v4()
				);

				let Disposable = Disposable::WithCallback(Box::new(|| {}));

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
					Disposable,
					Extra,
				))
			},

			"env.clipboard.readText" => {
				let Text = API
					.env
					.ClipboardReadText()
					.await
					.map_err(|e| anyhow::anyhow!("{}", e))?;

				Ok(serde_json::json!(Text))
			},

			"env.clipboard.writeText" => {
				let Text = Arg_Str(args, 0, method)?;

				API.env
					.ClipboardWriteText(Text)
					.await
					.map_err(|e| anyhow::anyhow!("{}", e))?;

				Ok(serde_json::json!(true))
			},

			"env.openExternal" => {
				let URI = Arg_Uri(args, 0, method)?;

				let Opened = API
					.env
					.OpenExternal(URI)
					.await
					.map_err(|e| anyhow::anyhow!("{}", e))?;

				Ok(serde_json::json!(Opened))
			},

			"env.asExternalUri" => {
				let URI = Arg_Uri(args, 0, method)?;

				let Resolved = API
					.env
					.AsExternalUri(URI)
					.await
					.map_err(|e| anyhow::anyhow!("{}", e))?;

				Ok(serde_json::json!(Resolved))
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

				let _ = self
					.command_registrations
					.insert(ID.clone(), extension_id.to_string());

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

				let _ = self
					.text_editor_command_registrations
					.insert(ID.clone(), extension_id.to_string());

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

				let Result:serde_json::Value = API
					.commands
					.ExecuteCommand(ID, CommandArgs)
					.await
					.map_err(|e| anyhow::anyhow!("{}", e))?;

				Ok(Result)
			},

			"extensions.all" => Ok(serde_json::json!(API.extensions.all())),

			"extensions.getExtension" => {
				let ID = Arg_Str(args, 0, method)?;

				Ok(serde_json::json!(API.extensions.GetExtension(ID)))
			},

			"extensions.onDidChange" => {
				let Disposable = API.extensions.OnDidChange();

				Ok(self.Event_Handle(extension_id, method, args, Disposable))
			},

			"workspace.workspaceFolders" => {
				Ok(serde_json::json!(API.workspace.WorkspaceFolders()))
			},

			"workspace.asRelativePath" => {
				let Path = Arg_Str(args, 0, method)?;

				Ok(serde_json::json!(API.workspace.AsRelativePath(&Path)))
			},

			"workspace.getConfiguration" => {
				let Section = args
					.first()
					.and_then(serde_json::Value::as_str)
					.map(String::from);

				Ok(API.workspace.GetConfiguration(Section).Snapshot())
			},

			"workspace.encode" => {
				let Content = Arg_Str(args, 0, method)?;

				let Options = args.get(1).cloned();

				let Bytes = API
					.workspace
					.Encode(&Content, Options)
					.await
					.map_err(|e| anyhow::anyhow!("{}", e))?;

				Ok(serde_json::json!(Bytes))
			},

			"workspace.decode" => {
				let Content = Arg_Bytes(args, 0, method)?;

				let Options = args.get(1).cloned();

				let Text = API
					.workspace
					.Decode(&Content, Options)
					.await
					.map_err(|e| anyhow::anyhow!("{}", e))?;

				Ok(serde_json::json!(Text))
			},

			"workspace.fs.readFile" => {
				let URI = Arg_Uri(args, 0, method)?;

				let Bytes = API
					.workspace
					.fs
					.ReadFile(&URI)
					.await
					.map_err(|e| anyhow::anyhow!("{}", e))?;

				Ok(serde_json::json!(Bytes))
			},

			"workspace.fs.writeFile" => {
				let URI = Arg_Uri(args, 0, method)?;

				let Content = Arg_Bytes(args, 1, method)?;

				API.workspace
					.fs
					.WriteFile(&URI, &Content)
					.await
					.map_err(|e| anyhow::anyhow!("{}", e))?;

				Ok(serde_json::json!(true))
			},

			"workspace.fs.stat" => {
				let URI = Arg_Uri(args, 0, method)?;

				let Stat = API
					.workspace
					.fs
					.Stat(&URI)
					.await
					.map_err(|e| anyhow::anyhow!("{}", e))?;

				Ok(serde_json::json!(Stat))
			},

			"workspace.fs.readDirectory" => {
				let URI = Arg_Uri(args, 0, method)?;

				let Entries = API
					.workspace
					.fs
					.ReadDirectory(&URI)
					.await
					.map_err(|e| anyhow::anyhow!("{}", e))?;

				Ok(serde_json::json!(Entries))
			},

			"workspace.fs.createDirectory" => {
				let URI = Arg_Uri(args, 0, method)?;

				API.workspace
					.fs
					.CreateDirectory(&URI)
					.await
					.map_err(|e| anyhow::anyhow!("{}", e))?;

				Ok(serde_json::json!(true))
			},

			"workspace.fs.delete" => {
				let URI = Arg_Uri(args, 0, method)?;

				let Options = args.get(1).cloned();

				API.workspace
					.fs
					.Delete(&URI, Options)
					.await
					.map_err(|e| anyhow::anyhow!("{}", e))?;

				Ok(serde_json::json!(true))
			},

			"workspace.fs.rename" => {
				let Source = Arg_Uri(args, 0, method)?;

				let Target = Arg_Uri(args, 1, method)?;

				let Options = args.get(2).cloned();

				API.workspace
					.fs
					.Rename(&Source, &Target, Options)
					.await
					.map_err(|e| anyhow::anyhow!("{}", e))?;

				Ok(serde_json::json!(true))
			},

			"workspace.fs.copy" => {
				let Source = Arg_Uri(args, 0, method)?;

				let Target = Arg_Uri(args, 1, method)?;

				let Options = args.get(2).cloned();

				API.workspace
					.fs
					.Copy(&Source, &Target, Options)
					.await
					.map_err(|e| anyhow::anyhow!("{}", e))?;

				Ok(serde_json::json!(true))
			},

			"workspace.findFiles" => {
				let Include = Arg_Stringish(args, 0);

				let Exclude = Arg_Stringish(args, 1);

				let Files = API
					.workspace
					.FindFiles(Include, Exclude)
					.await
					.map_err(|e| anyhow::anyhow!("{}", e))?;

				Ok(serde_json::json!(Files))
			},

			"workspace.openTextDocument" => {
				let URI = Arg_Uri(args, 0, method)?;

				let Document = API
					.workspace
					.OpenTextDocument(URI)
					.await
					.map_err(|e| anyhow::anyhow!("{}", e))?;

				Ok(serde_json::json!(Document))
			},

			"workspace.applyEdit" => {
				let Edit =
					args.first().cloned().unwrap_or(serde_json::Value::Null);

				let Result = API
					.workspace
					.ApplyEdit(Edit)
					.await
					.map_err(|e| anyhow::anyhow!("{}", e))?;

				Ok(Result)
			},

			"workspace.getWorkspaceFolder" => {
				let URI = Arg_Uri(args, 0, method)?;

				Ok(serde_json::json!(API.workspace.GetWorkspaceFolder(&URI)))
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
				let URI = Arg_Uri(args, 0, method)?;

				let Path = API
					.workspace
					.SaveAs(URI)
					.await
					.map_err(|e| anyhow::anyhow!("{}", e))?;

				Ok(serde_json::json!(Path))
			},

			"workspace.openNotebookDocument" => {
				let URI = Arg_Uri(args, 0, method)?;

				let Document = API
					.workspace
					.OpenNotebookDocument(URI)
					.await
					.map_err(|e| anyhow::anyhow!("{}", e))?;

				Ok(serde_json::json!(Document))
			},

			"workspace.updateWorkspaceFolders" => {
				let Start = args
					.first()
					.and_then(serde_json::Value::as_u64)
					.map(|Value| Value as u32);

				let DeleteCount = args
					.get(1)
					.and_then(serde_json::Value::as_u64)
					.map(|Value| Value as u32);

				let Added = args
					.get(2)
					.and_then(serde_json::Value::as_array)
					.map(|Items| {
						Items
							.iter()
							.filter_map(|Item| {
								serde_json::from_value::<WorkspaceFolder>(
									Item.clone(),
								)
								.ok()
							})
							.collect::<Vec<WorkspaceFolder>>()
					});

				let Result = API
					.workspace
					.UpdateWorkspaceFolders(Start, DeleteCount, Added)
					.await
					.map_err(|e| anyhow::anyhow!("{}", e))?;

				Ok(serde_json::json!(Result))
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
				let Disposable = API.workspace.OnDidChangeTextDocument();

				Ok(self.Event_Handle(extension_id, method, args, Disposable))
			},

			"workspace.onDidOpenTextDocument" => {
				let Disposable = API.workspace.OnDidOpenTextDocument();

				Ok(self.Event_Handle(extension_id, method, args, Disposable))
			},

			"workspace.onDidCloseTextDocument" => {
				let Disposable = API.workspace.OnDidCloseTextDocument();

				Ok(self.Event_Handle(extension_id, method, args, Disposable))
			},

			"workspace.onDidSaveTextDocument" => {
				let Disposable = API.workspace.OnDidSaveTextDocument();

				Ok(self.Event_Handle(extension_id, method, args, Disposable))
			},

			"workspace.onWillSaveTextDocument" => {
				let Disposable = API.workspace.OnWillSaveTextDocument();

				Ok(self.Event_Handle(extension_id, method, args, Disposable))
			},

			"workspace.onDidChangeConfiguration" => {
				let Disposable = API.workspace.OnDidChangeConfiguration();

				Ok(self.Event_Handle(extension_id, method, args, Disposable))
			},

			"workspace.onDidChangeWorkspaceFolders" => {
				let Disposable = API.workspace.OnDidChangeWorkspaceFolders();

				Ok(self.Event_Handle(extension_id, method, args, Disposable))
			},

			"workspace.onDidCreateFiles" => {
				let Disposable = API.workspace.OnDidCreateFiles();

				Ok(self.Event_Handle(extension_id, method, args, Disposable))
			},

			"workspace.onDidDeleteFiles" => {
				let Disposable = API.workspace.OnDidDeleteFiles();

				Ok(self.Event_Handle(extension_id, method, args, Disposable))
			},

			"workspace.onDidRenameFiles" => {
				let Disposable = API.workspace.OnDidRenameFiles();

				Ok(self.Event_Handle(extension_id, method, args, Disposable))
			},

			"workspace.onWillCreateFiles" => {
				let Disposable = API.workspace.OnWillCreateFiles();

				Ok(self.Event_Handle(extension_id, method, args, Disposable))
			},

			"workspace.onWillDeleteFiles" => {
				let Disposable = API.workspace.OnWillDeleteFiles();

				Ok(self.Event_Handle(extension_id, method, args, Disposable))
			},

			"workspace.onWillRenameFiles" => {
				let Disposable = API.workspace.OnWillRenameFiles();

				Ok(self.Event_Handle(extension_id, method, args, Disposable))
			},

			"workspace.onDidGrantWorkspaceTrust" => {
				let Disposable = API.workspace.OnDidGrantWorkspaceTrust();

				Ok(self.Event_Handle(extension_id, method, args, Disposable))
			},

			"workspace.onDidChangeNotebookDocument" => {
				let Disposable = API.workspace.OnDidChangeNotebookDocument();

				Ok(self.Event_Handle(extension_id, method, args, Disposable))
			},

			"workspace.onDidOpenNotebookDocument" => {
				let Disposable = API.workspace.OnDidOpenNotebookDocument();

				Ok(self.Event_Handle(extension_id, method, args, Disposable))
			},

			"workspace.onDidCloseNotebookDocument" => {
				let Disposable = API.workspace.OnDidCloseNotebookDocument();

				Ok(self.Event_Handle(extension_id, method, args, Disposable))
			},

			"workspace.onDidSaveNotebookDocument" => {
				let Disposable = API.workspace.OnDidSaveNotebookDocument();

				Ok(self.Event_Handle(extension_id, method, args, Disposable))
			},

			"workspace.onWillSaveNotebookDocument" => {
				let Disposable = API.workspace.OnWillSaveNotebookDocument();

				Ok(self.Event_Handle(extension_id, method, args, Disposable))
			},

			"window.showInformationMessage" => {
				let Message = Arg_Str_Or(args, 0, "");

				let Items = if args.len() > 1 {
					Some(serde_json::json!(args[1..].to_vec()))
				} else {
					None
				};

				let ID = API
					.window
					.ShowMessage("info", &Message, Items)
					.await
					.map_err(|e| anyhow::anyhow!("{}", e))?;

				Ok(serde_json::json!(ID))
			},

			"window.showWarningMessage" => {
				let Message = Arg_Str_Or(args, 0, "");

				let Items = if args.len() > 1 {
					Some(serde_json::json!(args[1..].to_vec()))
				} else {
					None
				};

				let ID = API
					.window
					.ShowMessage("warning", &Message, Items)
					.await
					.map_err(|e| anyhow::anyhow!("{}", e))?;

				Ok(serde_json::json!(ID))
			},

			"window.showErrorMessage" => {
				let Message = Arg_Str_Or(args, 0, "");

				let Items = if args.len() > 1 {
					Some(serde_json::json!(args[1..].to_vec()))
				} else {
					None
				};

				let ID = API
					.window
					.ShowMessage("error", &Message, Items)
					.await
					.map_err(|e| anyhow::anyhow!("{}", e))?;

				Ok(serde_json::json!(ID))
			},

			"window.showQuickPick" => {
				let Items = Arg_Items(args, 0);

				let Options = args.get(1).cloned();

				let Selection = API
					.window
					.ShowQuickPickItems(Items, Options)
					.await
					.map_err(|e| anyhow::anyhow!("{}", e))?;

				Ok(serde_json::json!(Selection))
			},

			"window.showInputBox" => {
				let (Prompt, Options) = match args.first() {
					Some(serde_json::Value::Object(Object)) => {
						let Prompt = Object
							.get("prompt")
							.and_then(serde_json::Value::as_str)
							.unwrap_or("")
							.to_string();

						let mut Options = Object.clone();

						let _ = Options.remove("prompt");

						(Prompt, Some(serde_json::Value::Object(Options)))
					},

					_ => (Arg_Str_Or(args, 0, ""), args.get(1).cloned()),
				};

				let Value = API
					.window
					.ShowInputBoxWithOptions(Prompt, Options)
					.await
					.map_err(|e| anyhow::anyhow!("{}", e))?;

				Ok(serde_json::json!(Value))
			},

			"window.showOpenDialog" => {
				let Options = Unwrap_Options(args);

				let Paths = API
					.window
					.ShowOpenDialog(Options)
					.await
					.map_err(|e| anyhow::anyhow!("{}", e))?;

				Ok(serde_json::json!(Paths))
			},

			"window.showSaveDialog" => {
				let Options = Unwrap_Options(args);

				let Path = API
					.window
					.ShowSaveDialog(Options)
					.await
					.map_err(|e| anyhow::anyhow!("{}", e))?;

				Ok(serde_json::json!(Path))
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
					let Folder =
						API.workspace.WorkspaceFolders().into_iter().next();

					Ok(serde_json::json!(Folder))
				}
			},

			"window.showTextDocument" => {
				let URI = Arg_Uri(args, 0, method)?;

				let Options = args.get(1).cloned();

				let Editor = API
					.window
					.ShowTextDocumentWithOptions(URI, Options)
					.await
					.map_err(|e| anyhow::anyhow!("{}", e))?;

				Ok(serde_json::json!(Editor))
			},

			"window.showNotebookDocument" => {
				let URI = Arg_Uri(args, 0, method)?;

				let Editor = API
					.window
					.ShowNotebookDocument(URI)
					.await
					.map_err(|e| anyhow::anyhow!("{}", e))?;

				Ok(serde_json::json!(Editor))
			},

			"window.createOutputChannel" => {
				let Name = Arg_Str(args, 0, method)?;

				let Channel = API.window.CreateOutputChannel(Name.clone());

				let ChannelForDispose = Channel.clone();

				let Disposable =
					Disposable::WithCallback(Box::new(move || {
						ChannelForDispose.dispose();
					}));

				let Extra = serde_json::json!({ "name": Name.clone() });

				Ok(self.Handle_Result(
					extension_id,
					method,
					&Name,
					Disposable,
					Extra,
				))
			},

			"window.createTerminal" => {
				let Name = Arg_Str_Or(args, 0, "terminal");

				let Shell = Arg_Str_Or(args, 1, "");

				let Disposable = API.terminal.CreateTerminal(&Name, &Shell);

				let TerminalInfo = API
					.terminal
					.LocalTerminals()
					.into_iter()
					.last()
					.unwrap_or_else(|| serde_json::json!({}));

				let Extra = serde_json::json!({
					"name": Name.clone(),
					"shell": Shell,
					"terminalHandle": TerminalInfo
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

				let Timeout = args.get(1).and_then(serde_json::Value::as_u64);

				let Disposable = API.window.SetStatusBarMessage(&Text, Timeout);

				let Target = format!("status-{}", uuid::Uuid::new_v4());

				Ok(self.Handle_Result(
					extension_id,
					method,
					&Target,
					Disposable,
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

				let Target = self.Resolve_Handle_Id(&ID);

				let Increment = args.get(1).and_then(serde_json::Value::as_f64);

				let Message = args
					.get(2)
					.and_then(serde_json::Value::as_str)
					.map(String::from);

				API.window
					.ReportProgress(&Target, Increment, Message)
					.map_err(|e| anyhow::anyhow!("{}", e))?;

				Ok(serde_json::json!({ "id": Target }))
			},

			"window.progress.end" => {
				let ID = Arg_Str(args, 0, method)?;

				let Target = self.Resolve_Handle_Id(&ID);

				API.window
					.EndProgress(&Target)
					.map_err(|e| anyhow::anyhow!("{}", e))?;

				let Handle = if self.handles.contains_key(&ID) {
					ID.clone()
				} else {
					self.Find_Handle("window.withProgress", &ID)
						.unwrap_or_else(|| ID.clone())
				};

				let Disposed = self.DisposeHandle(&Handle);

				Ok(serde_json::json!({
					"disposed": Disposed,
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

				let Disposed = self.DisposeHandle(&Handle);

				Ok(serde_json::json!({
					"disposed": Disposed,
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

				let TerminalID = Data
					.get("terminalHandle")
					.and_then(serde_json::Value::as_u64)
					.unwrap_or(0) as u32;

				API.terminal
					.SendText(TerminalID, &Text)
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

				let URI = Arg_Uri(args, 1, method)?;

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

				let Collection =
					API.languages.CreateDiagnosticCollection(Some(Name));

				Collection.SetRaw(URI, Diagnostics);

				Ok(serde_json::json!({ "handle": Handle, "updated": true }))
			},

			"languages.diagnosticCollection.delete" => {
				let Handle = Arg_Str(args, 0, method)?;

				let URI = Arg_Uri(args, 1, method)?;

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

				let Collection =
					API.languages.CreateDiagnosticCollection(Some(Name));

				Collection.delete(URI);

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

				let Collection =
					API.languages.CreateDiagnosticCollection(Some(Name));

				Collection.clear();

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
						"timestamp": std::time::SystemTime::now()
							.duration_since(std::time::UNIX_EPOCH)
							.map(|Duration| Duration.as_millis() as u64)
							.unwrap_or(0),
					}));
				}

				Ok(serde_json::json!({
					"handle": Handle,
					"recorded": true,
				}))
			},

			"env.telemetryLogger.entries" => {
				let Events = self
					.telemetry_events
					.lock()
					.map(|Events| (*Events).clone())
					.unwrap_or_default();

				Ok(serde_json::json!(Events))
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
				let Editor = API
					.window
					.ActiveTextEditorAsync()
					.await
					.map_err(|e| anyhow::anyhow!("{}", e))?;

				Ok(serde_json::json!(Editor))
			},

			"window.visibleTextEditors" => {
				let Editors = API
					.window
					.VisibleTextEditorsAsync()
					.await
					.map_err(|e| anyhow::anyhow!("{}", e))?;

				Ok(serde_json::json!(Editors))
			},

			"window.state" => {
				let State = API
					.window
					.StateAsync()
					.await
					.map_err(|e| anyhow::anyhow!("{}", e))?;

				Ok(State)
			},

			"window.activeColorTheme" => {
				let Theme = API
					.window
					.ActiveColorThemeAsync()
					.await
					.map_err(|e| anyhow::anyhow!("{}", e))?;

				Ok(Theme)
			},

			"window.activeTerminal" => {
				let Terminal = API
					.terminal
					.ActiveTerminal()
					.await
					.map_err(|e| anyhow::anyhow!("{}", e))?;

				Ok(serde_json::json!(Terminal))
			},

			"window.terminals" => {
				let Terminals = API
					.terminal
					.Terminals()
					.await
					.map_err(|e| anyhow::anyhow!("{}", e))?;

				Ok(serde_json::json!(Terminals))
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
				let ID = Arg_Str(args, 0, method)?;

				let Disposable = API.window.RegisterUriHandler(&ID);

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
				let ID = Arg_Str(args, 0, method)?;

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
				let ID = Arg_Str(args, 0, method)?;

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
				let Disposable = API.window.CreateQuickPick();

				let ID = format!("quickPick-{}", uuid::Uuid::new_v4());

				Ok(self.Handle_Result(
					extension_id,
					method,
					&ID,
					Disposable,
					serde_json::json!({ "kind": "quickPick" }),
				))
			},

			"window.createInputBox" => {
				let Disposable = API.window.CreateInputBox();

				let ID = format!("inputBox-{}", uuid::Uuid::new_v4());

				Ok(self.Handle_Result(
					extension_id,
					method,
					&ID,
					Disposable,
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
				let ID = Arg_Str(args, 0, method)?;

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
				let Disposable = API.window.OnDidChangeActiveTextEditor();

				Ok(self.Event_Handle(extension_id, method, args, Disposable))
			},

			"window.onDidChangeVisibleTextEditors" => {
				let Disposable = API.window.OnDidChangeVisibleTextEditors();

				Ok(self.Event_Handle(extension_id, method, args, Disposable))
			},

			"window.onDidChangeTextEditorSelection" => {
				let Disposable = API.window.OnDidChangeTextEditorSelection();

				Ok(self.Event_Handle(extension_id, method, args, Disposable))
			},

			"window.onDidChangeActiveColorTheme" => {
				let Disposable = API.window.OnDidChangeActiveColorTheme();

				Ok(self.Event_Handle(extension_id, method, args, Disposable))
			},

			"window.onDidOpenTerminal" => {
				let Disposable = API.window.OnDidOpenTerminal();

				Ok(self.Event_Handle(extension_id, method, args, Disposable))
			},

			"window.onDidCloseTerminal" => {
				let Disposable = API.window.OnDidCloseTerminal();

				Ok(self.Event_Handle(extension_id, method, args, Disposable))
			},

			"window.onDidChangeActiveTerminal" => {
				let Disposable = API.window.OnDidChangeActiveTerminal();

				Ok(self.Event_Handle(extension_id, method, args, Disposable))
			},

			"window.onDidChangeTerminalState" => {
				let Disposable = API.window.OnDidChangeTerminalState();

				Ok(self.Event_Handle(extension_id, method, args, Disposable))
			},

			"window.onDidChangeTerminalShellIntegration" => {
				let Disposable =
					API.window.OnDidChangeTerminalShellIntegration();

				Ok(self.Event_Handle(extension_id, method, args, Disposable))
			},

			"window.onDidStartTerminalShellExecution" => {
				let Disposable = API.window.OnDidStartTerminalShellExecution();

				Ok(self.Event_Handle(extension_id, method, args, Disposable))
			},

			"window.onDidEndTerminalShellExecution" => {
				let Disposable = API.window.OnDidEndTerminalShellExecution();

				Ok(self.Event_Handle(extension_id, method, args, Disposable))
			},

			"window.onDidChangeTextEditorVisibleRanges" => {
				let Disposable =
					API.window.OnDidChangeTextEditorVisibleRanges();

				Ok(self.Event_Handle(extension_id, method, args, Disposable))
			},

			"window.onDidChangeTextEditorOptions" => {
				let Disposable = API.window.OnDidChangeTextEditorOptions();

				Ok(self.Event_Handle(extension_id, method, args, Disposable))
			},

			"window.onDidChangeTextEditorViewColumn" => {
				let Disposable = API.window.OnDidChangeTextEditorViewColumn();

				Ok(self.Event_Handle(extension_id, method, args, Disposable))
			},

			"window.onDidChangeWindowState" => {
				let Disposable = API.window.OnDidChangeWindowState();

				Ok(self.Event_Handle(extension_id, method, args, Disposable))
			},

			"window.onDidChangeActiveNotebookEditor" => {
				let Disposable = API.window.OnDidChangeActiveNotebookEditor();

				Ok(self.Event_Handle(extension_id, method, args, Disposable))
			},

			"window.onDidChangeVisibleNotebookEditors" => {
				let Disposable = API.window.OnDidChangeVisibleNotebookEditors();

				Ok(self.Event_Handle(extension_id, method, args, Disposable))
			},

			"window.onDidChangeNotebookEditorSelection" => {
				let Disposable =
					API.window.OnDidChangeNotebookEditorSelection();

				Ok(self.Event_Handle(extension_id, method, args, Disposable))
			},

			"window.onDidChangeNotebookEditorVisibleRanges" => {
				let Disposable =
					API.window.OnDidChangeNotebookEditorVisibleRanges();

				Ok(self.Event_Handle(extension_id, method, args, Disposable))
			},

			"languages.getLanguages" => {
				let Languages = API.languages.GetLanguagesAsync().await;

				Ok(serde_json::json!(Languages))
			},

			"languages.match" => {
				let Selector = Arg_Selector(args, 0);

				let (Uri, Language) = Arg_Document(args, 1);

				Ok(serde_json::json!(
					API.languages.Match(&Selector, &Uri, &Language)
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
					format!("diagnostics-{}", uuid::Uuid::new_v4())
				});

				let Extra = serde_json::json!({ "name": Name });

				Ok(self.Handle_Result(
					extension_id,
					method,
					&Target,
					Disposable,
					Extra,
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
				let URI = Arg_Uri(args, 0, method)?;

				let Language = Arg_Str(args, 1, method)?;

				API.languages
					.SetTextDocumentLanguage(&URI, &Language)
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
				let Disposable = API.languages.OnDidChangeDiagnostics();

				Ok(self.Event_Handle(extension_id, method, args, Disposable))
			},

			"languages.registerCompletionItemProvider" => {
				let Selector = Arg_Selector(args, 0);

				let Triggers = Arg_Strings(args, 2);

				let Disposable = API
					.languages
					.RegisterCompletionItemProvider(
						Selector,
						EmptyCompletionProvider,
						Some(Triggers),
					)
					.await
					.map_err(|e| anyhow::anyhow!("{}", e))?;

				Ok(self.Provider_Handle(extension_id, method, args, Disposable))
			},

			"languages.registerHoverProvider" => {
				let Selector = Arg_Selector(args, 0);

				let Disposable = API.languages.RegisterHoverProvider(Selector);

				Ok(self.Provider_Handle(extension_id, method, args, Disposable))
			},

			"languages.registerDefinitionProvider" => {
				let Selector = Arg_Selector(args, 0);

				let Disposable =
					API.languages.RegisterDefinitionProvider(Selector);

				Ok(self.Provider_Handle(extension_id, method, args, Disposable))
			},

			"languages.registerReferenceProvider" => {
				let Selector = Arg_Selector(args, 0);

				let Disposable =
					API.languages.RegisterReferenceProvider(Selector);

				Ok(self.Provider_Handle(extension_id, method, args, Disposable))
			},

			"languages.registerCodeActionsProvider" => {
				let Selector = Arg_Selector(args, 0);

				let Disposable =
					API.languages.RegisterCodeActionsProvider(Selector);

				Ok(self.Provider_Handle(extension_id, method, args, Disposable))
			},

			"languages.registerDocumentHighlightProvider" => {
				let Selector = Arg_Selector(args, 0);

				let Disposable =
					API.languages.RegisterDocumentHighlightProvider(Selector);

				Ok(self.Provider_Handle(extension_id, method, args, Disposable))
			},

			"languages.registerDocumentSymbolProvider" => {
				let Selector = Arg_Selector(args, 0);

				let Disposable =
					API.languages.RegisterDocumentSymbolProvider(Selector);

				Ok(self.Provider_Handle(extension_id, method, args, Disposable))
			},

			"languages.registerWorkspaceSymbolProvider" => {
				let Disposable =
					API.languages.RegisterWorkspaceSymbolProvider();

				Ok(self.Provider_Handle(extension_id, method, args, Disposable))
			},

			"languages.registerRenameProvider" => {
				let Selector = Arg_Selector(args, 0);

				let Disposable = API.languages.RegisterRenameProvider(Selector);

				Ok(self.Provider_Handle(extension_id, method, args, Disposable))
			},

			"languages.registerDocumentFormattingEditProvider" => {
				let Selector = Arg_Selector(args, 0);

				let Disposable = API
					.languages
					.RegisterDocumentFormattingEditProvider(Selector);

				Ok(self.Provider_Handle(extension_id, method, args, Disposable))
			},

			"languages.registerDocumentRangeFormattingEditProvider" => {
				let Selector = Arg_Selector(args, 0);

				let Disposable = API
					.languages
					.RegisterDocumentRangeFormattingEditProvider(Selector);

				Ok(self.Provider_Handle(extension_id, method, args, Disposable))
			},

			"languages.registerOnTypeFormattingEditProvider" => {
				let Selector = Arg_Selector(args, 0);

				let Disposable = API
					.languages
					.RegisterOnTypeFormattingEditProvider(Selector, Vec::new());

				Ok(self.Provider_Handle(extension_id, method, args, Disposable))
			},

			"languages.registerSignatureHelpProvider" => {
				let Selector = Arg_Selector(args, 0);

				let Disposable =
					API.languages.RegisterSignatureHelpProvider(Selector);

				Ok(self.Provider_Handle(extension_id, method, args, Disposable))
			},

			"languages.registerCodeLensProvider" => {
				let Selector = Arg_Selector(args, 0);

				let Disposable =
					API.languages.RegisterCodeLensProvider(Selector);

				Ok(self.Provider_Handle(extension_id, method, args, Disposable))
			},

			"languages.registerFoldingRangeProvider" => {
				let Selector = Arg_Selector(args, 0);

				let Disposable =
					API.languages.RegisterFoldingRangeProvider(Selector);

				Ok(self.Provider_Handle(extension_id, method, args, Disposable))
			},

			"languages.registerSelectionRangeProvider" => {
				let Selector = Arg_Selector(args, 0);

				let Disposable =
					API.languages.RegisterSelectionRangeProvider(Selector);

				Ok(self.Provider_Handle(extension_id, method, args, Disposable))
			},

			"languages.registerDocumentSemanticTokensProvider" => {
				let Selector = Arg_Selector(args, 0);

				let Disposable = API
					.languages
					.RegisterDocumentSemanticTokensProvider(Selector);

				Ok(self.Provider_Handle(extension_id, method, args, Disposable))
			},

			"languages.registerDocumentRangeSemanticTokensProvider" => {
				let Selector = Arg_Selector(args, 0);

				let Disposable = API
					.languages
					.RegisterDocumentRangeSemanticTokensProvider(Selector);

				Ok(self.Provider_Handle(extension_id, method, args, Disposable))
			},

			"languages.registerInlayHintsProvider" => {
				let Selector = Arg_Selector(args, 0);

				let Disposable =
					API.languages.RegisterInlayHintsProvider(Selector);

				Ok(self.Provider_Handle(extension_id, method, args, Disposable))
			},

			"languages.registerTypeHierarchyProvider" => {
				let Selector = Arg_Selector(args, 0);

				let Disposable =
					API.languages.RegisterTypeHierarchyProvider(Selector);

				Ok(self.Provider_Handle(extension_id, method, args, Disposable))
			},

			"languages.registerCallHierarchyProvider" => {
				let Selector = Arg_Selector(args, 0);

				let Disposable =
					API.languages.RegisterCallHierarchyProvider(Selector);

				Ok(self.Provider_Handle(extension_id, method, args, Disposable))
			},

			"languages.registerLinkedEditingRangeProvider" => {
				let Selector = Arg_Selector(args, 0);

				let Disposable =
					API.languages.RegisterLinkedEditingRangeProvider(Selector);

				Ok(self.Provider_Handle(extension_id, method, args, Disposable))
			},

			"languages.registerDeclarationProvider" => {
				let Selector = Arg_Selector(args, 0);

				let Disposable =
					API.languages.RegisterDeclarationProvider(Selector);

				Ok(self.Provider_Handle(extension_id, method, args, Disposable))
			},

			"languages.registerImplementationProvider" => {
				let Selector = Arg_Selector(args, 0);

				let Disposable =
					API.languages.RegisterImplementationProvider(Selector);

				Ok(self.Provider_Handle(extension_id, method, args, Disposable))
			},

			"languages.registerTypeDefinitionProvider" => {
				let Selector = Arg_Selector(args, 0);

				let Disposable =
					API.languages.RegisterTypeDefinitionProvider(Selector);

				Ok(self.Provider_Handle(extension_id, method, args, Disposable))
			},

			"languages.registerDocumentLinkProvider" => {
				let Selector = Arg_Selector(args, 0);

				let Disposable =
					API.languages.RegisterDocumentLinkProvider(Selector);

				Ok(self.Provider_Handle(extension_id, method, args, Disposable))
			},

			"languages.registerColorProvider" => {
				let Selector = Arg_Selector(args, 0);

				let Disposable = API.languages.RegisterColorProvider(Selector);

				Ok(self.Provider_Handle(extension_id, method, args, Disposable))
			},

			"languages.registerDocumentDropEditProvider" => {
				let Selector = Arg_Selector(args, 0);

				let Disposable =
					API.languages.RegisterDocumentDropEditProvider(Selector);

				Ok(self.Provider_Handle(extension_id, method, args, Disposable))
			},

			"languages.registerDocumentPasteEditProvider" => {
				let Selector = Arg_Selector(args, 0);

				let Disposable =
					API.languages.RegisterDocumentPasteEditProvider(Selector);

				Ok(self.Provider_Handle(extension_id, method, args, Disposable))
			},

			"languages.registerEvaluatableExpressionProvider" => {
				let Selector = Arg_Selector(args, 0);

				let Disposable = API
					.languages
					.RegisterEvaluatableExpressionProvider(Selector);

				Ok(self.Provider_Handle(extension_id, method, args, Disposable))
			},

			"languages.registerInlineValuesProvider" => {
				let Selector = Arg_Selector(args, 0);

				let Disposable =
					API.languages.RegisterInlineValuesProvider(Selector);

				Ok(self.Provider_Handle(extension_id, method, args, Disposable))
			},

			"languages.registerInlineCompletionItemProvider" => {
				let Selector = Arg_Selector(args, 0);

				let Disposable = API
					.languages
					.RegisterInlineCompletionItemProvider(Selector);

				Ok(self.Provider_Handle(extension_id, method, args, Disposable))
			},

			"languages.registerMultiDocumentHighlightProvider" => {
				let Selector = Arg_Selector(args, 0);

				let Disposable = API
					.languages
					.RegisterMultiDocumentHighlightProvider(Selector);

				Ok(self.Provider_Handle(extension_id, method, args, Disposable))
			},

			"languages.registerNewSymbolNamesProvider" => {
				let Selector = Arg_Selector(args, 0);

				let Disposable =
					API.languages.RegisterNewSymbolNamesProvider(Selector);

				Ok(self.Provider_Handle(extension_id, method, args, Disposable))
			},

			"languages.registerStructuralDiffProvider" => {
				let Selector = Arg_Selector(args, 0);

				let Disposable =
					API.languages.RegisterStructuralDiffProvider(Selector);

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
				let Task =
					args.first().cloned().unwrap_or(serde_json::Value::Null);

				API.tasks
					.ExecuteTask(Task)
					.map_err(|e| anyhow::anyhow!("{}", e))?;

				Ok(serde_json::json!(true))
			},

			"tasks.fetchTasks" => {
				let Filter = args.first().cloned();

				let Tasks = API
					.tasks
					.FetchTasks(Filter)
					.await
					.map_err(|e| anyhow::anyhow!("{}", e))?;

				Ok(serde_json::json!(Tasks))
			},

			"tasks.taskExecutions" => {
				let Executions = API
					.tasks
					.TaskExecutions()
					.await
					.map_err(|e| anyhow::anyhow!("{}", e))?;

				Ok(serde_json::json!(Executions))
			},

			"tasks.onDidStartTask" => {
				let Disposable = API.tasks.OnDidStartTask();

				Ok(self.Event_Handle(extension_id, method, args, Disposable))
			},

			"tasks.onDidEndTask" => {
				let Disposable = API.tasks.OnDidEndTask();

				Ok(self.Event_Handle(extension_id, method, args, Disposable))
			},

			"tasks.onDidStartTaskProcess" => {
				let Disposable = API.tasks.OnDidStartTaskProcess();

				Ok(self.Event_Handle(extension_id, method, args, Disposable))
			},

			"tasks.onDidEndTaskProcess" => {
				let Disposable = API.tasks.OnDidEndTaskProcess();

				Ok(self.Event_Handle(extension_id, method, args, Disposable))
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
				let Config =
					args.first().cloned().unwrap_or(serde_json::Value::Null);

				API.debug
					.StartDebugging(Config)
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
				let Session = API
					.debug
					.ActiveDebugSession()
					.await
					.map_err(|e| anyhow::anyhow!("{}", e))?;

				Ok(serde_json::json!(Session))
			},

			"debug.activeDebugConsole" => {
				let Console = API
					.debug
					.ActiveDebugConsole()
					.await
					.map_err(|e| anyhow::anyhow!("{}", e))?;

				Ok(serde_json::json!(Console))
			},

			"debug.activeStackItem" => {
				let Item = API
					.debug
					.ActiveStackItem()
					.await
					.map_err(|e| anyhow::anyhow!("{}", e))?;

				Ok(serde_json::json!(Item))
			},

			"debug.breakpoints" => {
				let Breakpoints = API
					.debug
					.Breakpoints()
					.await
					.map_err(|e| anyhow::anyhow!("{}", e))?;

				Ok(serde_json::json!(Breakpoints))
			},

			"debug.addBreakpoints" => {
				let Breakpoints = Arg_Array(args, 0);

				API.debug
					.AddBreakpoints(Breakpoints)
					.map_err(|e| anyhow::anyhow!("{}", e))?;

				Ok(serde_json::json!(true))
			},

			"debug.removeBreakpoints" => {
				let Breakpoints = Arg_Array(args, 0);

				API.debug
					.RemoveBreakpoints(Breakpoints)
					.map_err(|e| anyhow::anyhow!("{}", e))?;

				Ok(serde_json::json!(true))
			},

			"debug.asDebugSourceUri" => {
				let Source =
					args.first().cloned().unwrap_or(serde_json::Value::Null);

				let Uri = API
					.debug
					.AsDebugSourceUri(Source)
					.await
					.map_err(|e| anyhow::anyhow!("{}", e))?;

				Ok(serde_json::json!(Uri))
			},

			"debug.onDidStartDebugSession" => {
				let Disposable = API.debug.OnDidStartDebugSession();

				Ok(self.Event_Handle(extension_id, method, args, Disposable))
			},

			"debug.onDidTerminateDebugSession" => {
				let Disposable = API.debug.OnDidTerminateDebugSession();

				Ok(self.Event_Handle(extension_id, method, args, Disposable))
			},

			"debug.onDidChangeBreakpoints" => {
				let Disposable = API.debug.OnDidChangeBreakpoints();

				Ok(self.Event_Handle(extension_id, method, args, Disposable))
			},

			"debug.onDidChangeActiveDebugSession" => {
				let Disposable = API.debug.OnDidChangeActiveDebugSession();

				Ok(self.Event_Handle(extension_id, method, args, Disposable))
			},

			"debug.onDidChangeActiveStackItem" => {
				let Disposable = API.debug.OnDidChangeActiveStackItem();

				Ok(self.Event_Handle(extension_id, method, args, Disposable))
			},

			"debug.onDidReceiveDebugSessionCustomEvent" => {
				let Disposable =
					API.debug.OnDidReceiveDebugSessionCustomEvent();

				Ok(self.Event_Handle(extension_id, method, args, Disposable))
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
				let Selector =
					args.first().cloned().unwrap_or(serde_json::Value::Null);

				let Models = API
					.lm
					.SelectChatModels(Selector)
					.await
					.map_err(|e| anyhow::anyhow!("{}", e))?;

				Ok(serde_json::json!(Models))
			},

			"lm.tools" => {
				let Tools = API
					.lm
					.Tools()
					.await
					.map_err(|e| anyhow::anyhow!("{}", e))?;

				Ok(serde_json::json!(Tools))
			},

			"lm.invokeTool" => {
				let Name = Arg_Str(args, 0, method)?;

				let Input =
					args.get(1).cloned().unwrap_or(serde_json::Value::Null);

				let Result = API
					.lm
					.InvokeTool(&Name, Input)
					.await
					.map_err(|e| anyhow::anyhow!("{}", e))?;

				Ok(Result)
			},

			"lm.onDidChangeChatModels" => {
				let Disposable = API.lm.OnDidChangeChatModels();

				Ok(self.Event_Handle(extension_id, method, args, Disposable))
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
					API.lm.RegisterMcpServerDefinitionProvider(&ID);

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

				let Result = API
					.lm
					.ComputeEmbeddings(Input)
					.await
					.map_err(|e| anyhow::anyhow!("{}", e))?;

				Ok(Result)
			},

			"lm.embeddingModels" => {
				let Models = API
					.lm
					.EmbeddingModels()
					.await
					.map_err(|e| anyhow::anyhow!("{}", e))?;

				Ok(serde_json::json!(Models))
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
				let URI = Arg_Uri(args, 0, method)?;

				let Ignored = API
					.lm
					.FileIsIgnored(&URI)
					.await
					.map_err(|e| anyhow::anyhow!("{}", e))?;

				Ok(serde_json::json!(Ignored))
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
				let Definitions = API
					.lm
					.McpServerDefinitions()
					.await
					.map_err(|e| anyhow::anyhow!("{}", e))?;

				Ok(serde_json::json!(Definitions))
			},

			"lm.onDidChangeMcpServerDefinitions" => {
				let Disposable = API.lm.OnDidChangeMcpServerDefinitions();

				Ok(self.Event_Handle(extension_id, method, args, Disposable))
			},

			"lm.onDidChangeEmbeddingModels" => {
				let Disposable = API.lm.OnDidChangeEmbeddingModels();

				Ok(self.Event_Handle(extension_id, method, args, Disposable))
			},

			"lm.onDidChangeChatRequestTools" => {
				let Disposable = API.lm.OnDidChangeChatRequestTools();

				Ok(self.Event_Handle(extension_id, method, args, Disposable))
			},

			"authentication.getSession" => {
				let ProviderID = Arg_Str(args, 0, method)?;

				let Scopes = Arg_Strings(args, 1);

				let Session = API
					.authentication
					.GetSession(&ProviderID, Scopes)
					.await
					.map_err(|e| anyhow::anyhow!("{}", e))?;

				Ok(serde_json::json!(Session))
			},

			"authentication.getAccounts" => {
				let ProviderID = Arg_Str(args, 0, method)?;

				let Accounts = API
					.authentication
					.GetAccounts(&ProviderID)
					.await
					.map_err(|e| anyhow::anyhow!("{}", e))?;

				Ok(serde_json::json!(Accounts))
			},

			"authentication.onDidChangeSessions" => {
				let ProviderID = Arg_Str(args, 0, method)?;

				let Disposable =
					API.authentication.OnDidChangeSessions(&ProviderID);

				Ok(self.Event_Handle(extension_id, method, args, Disposable))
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
				let Message = Arg_Str(args, 0, method)?;

				let Values = if args.len() > 1 {
					args[1..].to_vec()
				} else {
					Vec::new()
				};

				Ok(serde_json::json!(API.l10n.T(&Message, &Values)))
			},

			"l10n.bundle" => Ok(API.l10n.Bundle()),

			"l10n.uri" => Ok(serde_json::json!(API.l10n.Uri())),

			_ => {
				Err(anyhow::anyhow!(
					"Built-in API method is not dispatched: {}",
					method
				))
			},
		}
	}
}

use crate::Host::Runtime::APIBridge::APIBridgeImpl::Struct;

use crate::Host::Runtime::APIBridge::Session::EmptyCompletionProvider::Struct as EmptyCompletionProvider;
use crate::Host::Runtime::APIBridge::Session::Selection::Struct as Selection;
use crate::Host::Runtime::APIBridge::Arguments::Scalar::Arg_Str::Fn as Arg_Str;
use crate::Host::Runtime::APIBridge::Arguments::Scalar::Arg_Str_Or::Fn as Arg_Str_Or;
use crate::Host::Runtime::APIBridge::Arguments::Scalar::Arg_Uri::Fn as Arg_Uri;
use crate::Host::Runtime::APIBridge::Arguments::Scalar::Arg_Stringish::Fn as Arg_Stringish;
use crate::Host::Runtime::APIBridge::Arguments::Scalar::Arg_Strings::Fn as Arg_Strings;
use crate::Host::Runtime::APIBridge::Arguments::Document::Arg_Items::Fn as Arg_Items;
use crate::Host::Runtime::APIBridge::Arguments::Document::Unwrap_Options::Fn as Unwrap_Options;
use crate::Host::Runtime::APIBridge::Arguments::Document::Arg_Document::Fn as Arg_Document;
use crate::Host::Runtime::APIBridge::Arguments::Document::Arg_Selector::Fn as Arg_Selector;
use crate::Host::Runtime::APIBridge::Arguments::Document::Arg_Array::Fn as Arg_Array;
use crate::Host::Runtime::APIBridge::Arguments::Document::Arg_Handles::Fn as Arg_Handles;
use crate::Host::Runtime::APIBridge::Arguments::Provider::Arg_Provider_Id::Fn as Arg_Provider_Id;
use crate::Host::Runtime::APIBridge::Arguments::Bytes::Arg_Bytes::Fn as Arg_Bytes;

use std::sync::Arc;

use bbtree::BBTreeMap;
use anyhow::Result;
use base64::Engine;
use serde::{Deserialize, Serialize};
use tokio::sync::RwLock;

use crate::{
	API::{
		Types::{
			Completion::CompletionItem::Struct as CompletionItem,
			Document::TextDocumentIdentifier::Struct as TextDocumentIdentifier,
			Geometry::Position::Struct as Position,
		},
		VSCode::{
			Contract::{
				Disposable::Struct as Disposable,
				DocumentSelector::Type as DocumentSelector,
			},
			ExtensionSurface::VSCodeAPI::Struct as VSCodeAPI,
			LanguageSurface::CompletionItemProvider::{
				CompletionContext::Struct as CompletionContext,
				CompletionItemProvider::Trait as CompletionItemProviderTrait,
			},
			WorkspaceSurface::Workspace::WorkspaceFolder::Struct as WorkspaceFolder,
		},
	},
	Transport::Strategy::Transport::Enum as Transport,
	WASM::Bridge::EventDispatcher::{EventDispatchResult::Struct as EventDispatchResult, Struct as GuestEventDispatcher},
	dev_log,
};
