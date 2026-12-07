(() => {
  const invoke = async (command, args) => {
    try { return await window.__TAURI__.core.invoke(command, args); }
    catch (error) { throw new Error(String(error)); }
  };
  window.lottery = {
    reset: () => invoke('reset_lottery'),
    state: () => invoke('get_state'),
    save: config => invoke('save_config', { config }),
    draw: count => invoke('draw_prizes', { count }),
    importPool: input => invoke('import_pool', { input }),
    exportPool: input => invoke('export_pool', { input }),
    deleteRecord: recordId => invoke('delete_record', { recordId }),
    clearHistory: () => invoke('clear_history'),
    export: () => invoke('export_history')
  };
})();
