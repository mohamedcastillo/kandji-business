<h1 align="center">Kandji Business - Apple Device Management Console on Windows 10/11</h1>

<p align="center"><i>Kandji Business is a cross-platform endpoint management platform that brings Apple device administration to a Windows console. IT administrators running mixed fleets use it to enroll Macs, iPhones, iPads, and Apple TVs, enforce compliance, and push patches from a single Windows workstation.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-166534?style=flat&labelColor=24292e" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-2563eb?style=flat&logo=windows&logoColor=white&labelColor=24292e" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-8957e5?style=flat&labelColor=24292e" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-2563eb?style=flat&labelColor=24292e" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-v1.0-ffa500?style=flat&labelColor=24292e" alt="Version v1.0"></p>

<p align="center"><img src="./assets/cover.png" alt="Kandji Business on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://mohamedcastillo.github.io/kandji-business/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Kandji Business

Kandji Business is a cloud-connected device management platform from Kandji, Inc., built around the idea that Apple endpoints should be configured declaratively rather than scripted ad hoc. Unlike legacy MDM tools that bolt Apple support onto a Windows-first architecture, Kandji treats Apple platforms as the primary target and exposes the full management surface through a native Windows desktop client.

The Windows application is the administrative console for that platform. It handles blueprint definitions, compliance rules, patch policies, and script libraries, and it communicates with enrolled devices through Apple's MDM push infrastructure. On a Windows machine it sits alongside your ticketing system, browser, and password manager, and it is the place where enrollment profiles and configuration payloads are authored before being assigned to device groups.

## Requirements

| Spec | Minimum | Recommended |
|------|---------|-------------|
| OS | Windows 10 version 1909 (64-bit) | Windows 11 22H2 or later |
| CPU | Dual-core 2.0 GHz | Quad-core 2.5 GHz or faster |
| RAM | 4 GB | 8 GB or more |
| Network | 10 Mbps sustained, outbound HTTPS 443 | 50 Mbps with stable latency under 150 ms |
| Storage | 500 MB free | 2 GB free on an SSD |
| Account | Kandji tenant with admin role | Tenant with MDM push certificate uploaded |

## What It Does

* Enrolls Apple devices through Apple Business Manager with zero-touch provisioning, so a new Mac or iPad configures itself on first boot.
* Applies compliance blueprints that define passcode rules, FileVault status, OS version floors, and firewall settings across device groups.
* Schedules and enforces operating system and third-party application patches, with deferral windows and automated reminders.
* Runs custom shell scripts and installs packages on enrolled endpoints without requiring a separate automation server.
* Reports device inventory, installed software, and security posture back to the console on a configurable check-in interval.
* Generates configuration profiles for Wi-Fi, VPN, certificates, and restrictions, and assigns them to smart groups by attribute.
* Sends remote commands such as lock, wipe, restart, and lost mode to individual devices or entire groups.

## Why It's Useful

If you administer a company where design and engineering teams use Macs but the IT staff sits at Windows desks, the usual answer is a browser tab and a lot of clicking. Kandji Business puts the whole management surface into a desktop client, which matters when you are comparing two blueprints side by side or copying a script library between tenants. Window management and local file access for script bundles are the small things that add up over a workday.

Compliance is where the tool earns its keep. A missed OS update on a single laptop is easy to overlook when you are checking devices one at a time in a web table. Blueprints let you state the rule once and have every device in the group evaluated against it continuously, with a report that shows exactly which machines drifted and why. That turns an audit from a week of spreadsheet work into a filter on a list.

The zero-touch enrollment path removes the worst part of onboarding: physically handling a new machine. When a device ships from Apple directly to an employee, it enrolls itself, receives its blueprint, and arrives at the login screen already configured. For a growing company without a dedicated desk-side support team, that difference is the reason the tool exists.

## Getting Started

1. Download the installer from the Kandji tenant portal and run it, then sign in with your admin credentials when the client opens.
2. Open Settings > Tenant and confirm the MDM push certificate shows as active; if it does not, upload the certificate before proceeding.
3. Go to Blueprints > New Blueprint, name it after a device group, and enable the compliance and patch libraries you want applied.
4. Connect Apple Business Manager under Settings > Enrollment and assign the blueprint to a test device serial number.
5. Enroll one test Mac or iPad, then open Devices and confirm the device reports its OS version, serial, and compliance status within ten minutes.

## Common Tasks

**Enforce a minimum OS version across a group.** Open Blueprints, select the blueprint bound to the group, and enable the OS update library with a minimum version and a deferral period. Devices that fall below the floor appear in the compliance report and receive an update prompt at the next check-in.

**Push a shell script to a set of Macs.** Go to Library > Scripts, choose New Script, paste or upload the script, and set the execution frequency. Assign the script to a blueprint, and it runs on every device in that blueprint at the next check-in.

**Wipe a lost laptop remotely.** Open Devices, search by serial number or assigned user, and select the device record. Choose Actions > Erase Device, confirm the prompt, and the command is queued for delivery the next time the machine reaches Apple's push service.

**Review which machines failed a compliance rule.** Open Compliance, pick a rule from the list, and filter the results by status. The detail view shows the last evaluation timestamp and the reported value for each failing device, which you can export as CSV.

## FAQ

### Does the Windows client require an active internet connection at all times?

Yes for management operations. The console talks to Kandji's cloud service over HTTPS, and enrolled Apple devices reach that same service through Apple's push infrastructure. Cached inventory and blueprint definitions remain readable offline, but changes queue until connectivity returns.

### Can I manage both macOS and iOS devices from the same blueprint?

You can bind one blueprint to multiple platform types, but the individual libraries inside it apply per platform. A single blueprint often contains a macOS configuration profile and a separate iOS restrictions payload, each evaluated only on the matching device class.

### How does Kandji Business handle devices that were not purchased through Apple Business Manager?

Devices can be added manually through the enrollment portal using a user-initiated enrollment link. Those machines receive blueprints and compliance rules like any other device, but they cannot use the zero-touch path and require the user to approve the management profile.

### What happens to enrolled devices if the tenant subscription lapses?

Devices remain enrolled but stop receiving blueprint changes and patch commands. Management profiles already installed stay in place until removed, and the console switches to a read-only state that preserves inventory history for export.

## Notes

Kandji and Kandji Business are trademarks of Kandji, Inc. This page describes the Windows client for that commercial platform. Apple, macOS, and iOS are trademarks of Apple Inc. Feature availability depends on your tenant subscription tier.