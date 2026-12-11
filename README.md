# Tacticus Planner Link

A small Windows tray app that hands your Tacticus game file to [Tacticus Planner](https://new.tacticusplanner.app) on the same PC, so the Planner can sync progress that the Tacticus API doesn't share: Incursion stars, campaign medals and Lightning Victories, and Onslaught positions.

- Reads one file: `%USERPROFILE%\AppData\LocalLow\Snowprint\Warhammer 40,000_ Tacticus\user_progression.json`, the game's own cache of your progress.
- Never reads your Tacticus login (`live-loki_user_data.json`) and never calls Snowprint's or the Planner's servers.
- Serves the file only on `127.0.0.1`, only to the Planner's web pages, and only when you click **Sync progress** in the Planner.

## Download and install

1. Download the installer (`.exe`) from the [latest release](https://github.com/TacticusPlanner/tacticus-planner-link/releases/latest). It needs Windows 10 or 11 and installs for your user only, without admin rights.
2. Run it. Link starts in the system tray. Whenever you start it yourself, from the Start menu or Windows search, a notification says it is running; if you don't see its icon, click the ^ arrow next to the clock.
3. Open the Link dialog in Tacticus Planner and click **Sync progress**.

Link starts with Windows by default, so the Planner can find it whenever you sync, and says so in a Windows notification the first time it runs. To stop that, right-click the tray icon and untick **Start with Windows**.

Link and its installer speak English, German, French and Spanish, following your Windows display language (English for any other).

## Update

Link doesn't update itself and never goes online on its own. The tray menu shows the version you have; **Check for updates** opens the latest release in your browser. To update, download that installer and run it over the old version: your settings stay. The Planner's Link dialog also says when a newer Link is out.

## Uninstall

Right-click the tray icon and choose **Uninstall**. Or open Windows **Settings → Apps → Installed apps**, find **Tacticus Planner Link** and choose **Uninstall**. Either way also removes the start-with-Windows entry.

## Privacy

This program will not transfer any information to other networked systems unless specifically requested by the user or the person installing or operating it.

Link only answers requests from Tacticus Planner pages open in your browser on the same PC, and sends the game file only after you click **Sync progress** there. What the Planner does with the file is covered by the [Tacticus Planner privacy policy](https://new.tacticusplanner.app/privacy).

## Code signing policy

Free code signing provided by [SignPath.io](https://about.signpath.io/), certificate by [SignPath Foundation](https://signpath.org/).

- Committers and reviewers: [@svehera](https://github.com/svehera)
- Approvers: [Owners](https://github.com/orgs/TacticusPlanner/people?query=role%3Aowner)

Every release is built from this repository by GitHub Actions ([release workflow](.github/workflows/release.yml)), and each signing request is approved by an approver.

## License

[MIT](LICENSE)
