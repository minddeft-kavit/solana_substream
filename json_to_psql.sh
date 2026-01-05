#!/bin/bash


DB_URL="postgres://eng_owner:7jW5CtLOdcTu@ep-nameless-field-a5c7j4n7-pooler.us-east-2.aws.neon.tech/eng?sslmode=require&channel_binding=require"


while IFS= read -r line; do

    if [[ $line == *"Reading SUBSTREAMS_API_TOKEN"* ]]; then
        continue
    fi
    

    echo "$line" | python3 -c "
import json
import sys

line = sys.stdin.read().strip()
if not line:
    sys.exit()

try:
    data = json.loads(line)
    if '@data' in data and 'tableChanges' in data['@data']:
        for change in data['@data']['tableChanges']:
            if change['operation'] == 'OPERATION_CREATE':
                table = change['table']
                fields = change['fields']
                
                columns = []
                values = []
                
                for field in fields:
                    columns.append(field['name'])
                    value = field['newValue']
                    if value.lower() in ['true', 'false']:
                        values.append(value.lower())
                    elif value.isdigit():
                        values.append(value)
                    else:
                        values.append(f\"'{value.replace('\"\"', '\"\"\"\"')}'\")
                
                sql = f\"INSERT INTO {table} ({', '.join(columns)}) VALUES ({', '.join(values)}) ON CONFLICT (trx_hash) DO UPDATE SET {', '.join([c + ' = EXCLUDED.' + c for c in columns])};\"
                print(sql)
except:
    pass
" | while IFS= read -r sql; do
        echo "Executing: $sql"
        psql "$DB_URL" -c "$sql"
    done
done