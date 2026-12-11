# Tacticus Planner Link

A small Windows tray app that hands your Tacticus game file to [Tacticus Planner](https://new.tacticusplanner.app) on the same PC.

- Reads one file: `%USERPROFILE%\AppData\LocalLow\Snowprint\Warhammer 40,000_ Tacticus\user_progression.json`, the game's own cache of your progress.
- Never reads your Tacticus login (`live-loki_user_data.json`) and never calls Snowprint's or the Planner's servers.
- Serves the file only on `127.0.0.1`, only to the Planner's web pages, and only when you click **Sync** in the Planner.

Install the latest release, then open the Link dialog in Tacticus Planner and click **Sync**.

Link runs in the tray from when you start it until you pick **Quit**. It doesn't start with Windows unless you tick **Start with Windows** in its tray menu.
