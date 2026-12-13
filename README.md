<h1 align="center">New Relic - Observability and APM agent on Windows 10/11</h1>
​
<p align="center"><img src="https://img.shields.io/badge/Status-Working-2ea44f?style=flat" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0a65c2?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-8957e5?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-3fb950?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026.1-6f42c1?style=flat" alt="Version 2026.1"></p>

<p align="center"><i>New Relic - application performance monitoring, infrastructure metrics, log management, alert policies</i></p>

<p align="center"><img src="./assets/cover.png" alt="New Relic on Windows, reference page banner" width="100%"></p>

<h2 align="center">🚀 Open the Setup Guide</h2>

<p align="center">
  <a href="https://floreskemal.github.io/new-relic/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About New Relic

New Relic is a cloud-based observability platform from New Relic, Inc. It collects telemetry from applications, servers, and logs through installed agents and forwards it to dashboards, alerts, and distributed traces.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 (64-bit) | Windows 11 (64-bit) |
| CPU | 2 cores | 4 cores or more |
| RAM | 4 GB | 8 GB or more |
| Network | Outbound HTTPS 443 to New Relic endpoints | Low-latency link to the closest data center region |
| Storage | 200 MB for agent and logs | 1 GB free if local log forwarding is enabled |
| Agent | .NET Framework 4.6.2 or .NET Core 3.1 runtime | Latest .NET agent MSI from the New Relic downloads page |

## Recipes

### Recipe 1: Install the .NET agent on an IIS host
​
Get a Windows IIS application reporting to New Relic in one pass.

1. Download the `NewRelicAgent_x64_<version>.msi` from the New Relic downloads page.
2. Run the MSI and accept the license, then close all IIS app pools when prompted.
3. Open the New Relic config tool from the Start menu, paste your license key, and click Save.
4. Restart IIS with `iisreset` and load the app once to confirm data appears under APM > Applications.

**Gotcha:** The installer silently skips 32-bit app pools unless you also run the x86 MSI.

### Recipe 2: Create an alert policy with a threshold condition

Turn a metric into a notification so you hear about problems first.

1. Go to Alerts & AI > Alert policies and click New alert policy.
2. Name the policy, then click Create a condition and pick APM Application metric.
3. Choose Response time, set the threshold and the 5-minute evaluation window.
4. Add a notification channel to the policy and click Save policy.

**Gotcha:** Conditions with no notification channel attached will fire but notify nobody.

### Recipe 3: Build a dashboard from NRQL queries

Pin the numbers you check every morning onto one page.

1. Open Dashboards and click Create a dashboard.
2. Add a widget, choose Query builder, and paste a NRQL query such as `SELECT average(duration) FROM Transaction FACET appName`.
3. Set the widget type to Line or Billboard, then click Save widget.
4. Drag widgets into place and share the dashboard link with your team.

**Gotcha:** A NRQL query scoped to `SINCE 1 hour ago` shows empty charts when nobody has hit the app.

### Recipe 4: Forward Windows event logs with the infrastructure agent

Ship Event Viewer channels into New Relic Logs.

1. Install the infrastructure agent MSI and confirm the service `newrelic-infra` is running.
2. Edit `C:\Program Files\New Relic\newrelic-infra\logging.d\windows.yml` and add the channels you want under `log`.
3. Save the file and restart the `newrelic-infra` service.
4. Filter in Logs UI by `logtype:"windows-event"` to verify entries arrive.

**Gotcha:** The default Windows YAML sample uses `winlog` input; mixing that with the `logging.d` config causes duplicate entries.

### Recipe 5: Enable distributed tracing across services

Follow one request through several Windows services.

1. In APM, open your application settings and enable Distributed tracing.
2. Confirm the .NET agent version supports it, then restart the app pool or service.
3. Generate traffic and open a trace in Distributed tracing to inspect spans.
4. Adjust sampling in the same settings page if trace volume is too high.

**Gotcha:** Services on different data center regions will not join into a single trace.

### Recipe 6: Add a synthetic monitor for a login page

Ping a critical URL from outside your network every few minutes.

1. Go to Synthetic monitoring and click Add a monitor.
2. Choose Ping or Simple browser, set the URL and frequency, and pick monitoring locations.
3. Save the monitor and attach it to an alert policy.
4. Run the monitor once with the Test button to confirm success before enabling it.

**Gotcha:** Simple browser monitors capture passwords in screenshots unless you mask the field in the script.

## FAQ

### How does the .NET agent send data to New Relic?

It posts compressed payloads over HTTPS 443 to the collector endpoint for your account region, using your license key for authentication.

### Can I run the infrastructure agent on the same host as the .NET agent?

Yes. Both MSIs coexist; they use separate services (`newrelic-infra` and the IIS-hosted profiler) and separate config directories.

### What happens if a host loses the license key?

The agents stop sending data and log a `license key invalid` message in `newrelic-agent.log`. Re-enter the key in the config tool and restart the service.

### Does the agent record SQL queries automatically?

For supported ADO.NET providers it records slow query segments by default; you can tune the threshold under the `transaction_tracer` block in `newrelic.config`.

## Notes

New Relic is a registered trademark of New Relic, Inc. Windows, IIS, and .NET are trademarks of Microsoft Corporation. Agent file paths, service names, and MSI versions may change between releases; confirm against the vendor documentation for your installed agent build.

<!-- m:0a902db4d9 -->

