-- Module tables carry the module key. Index and constraint names stay until
-- the migration baseline recreates them.
ALTER TABLE plugin_tree_refs RENAME TO trees_plugin_refs;
