---
title: Upgrading
weight: 7
---

Back up an existing activity table before importing data. The table uses v5 column names, nullable JSON collections and UTC SQL timestamps. The API accepts signed Unix seconds. Review custom columns, timezones and morph names, describe the schema to your database adapter and verify representative rows. Do not run the create-table migration over an existing table. Other SQL dialects need their own adapter and migration review.
