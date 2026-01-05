const readline = require('readline');
const { Client } = require('pg');

const connectionString = 'postgresql://eng_owner:7jW5CtLOdcTu@ep-nameless-field-a5c7j4n7-pooler.us-east-2.aws.neon.tech/eng';

const client = new Client({
  connectionString: connectionString,
  ssl: {
    rejectUnauthorized: false,
    require: true,
    sslmode: 'require'
  },
  connectionTimeout: 10000,
  query_timeout: 10000,
  statement_timeout: 10000,
  idle_in_transaction_session_timeout: 10000
});

const rl = readline.createInterface({
  input: process.stdin,
  output: process.stdout,
  terminal: false
});

async function processTableChange(change) {
  const { table, pk, operation, fields } = change;
  
  if (operation === 'OPERATION_CREATE' || operation === 'OPERATION_UPDATE') {
    const fieldNames = fields.map(f => f.name);
    const fieldValues = fields.map(f => f.newValue);
    const placeholders = fieldNames.map((_, i) => `$${i + 1}`);
    
    const query = `
      INSERT INTO ${table} (${fieldNames.join(', ')})
      VALUES (${placeholders.join(', ')})
      ON CONFLICT (trx_hash) DO UPDATE SET
      ${fieldNames.map(name => `${name} = EXCLUDED.${name}`).join(', ')}
    `;
    
    try {
      await client.query(query, fieldValues);
      console.log(`✓ Inserted/Updated ${table}: ${pk}`);
    } catch (err) {
      console.error(`✗ Error inserting into ${table}:`, err.message);
      console.error('Query:', query);
      console.error('Values:', fieldValues);
    }
  } else if (operation === 'OPERATION_DELETE') {
    try {
      await client.query(`DELETE FROM ${table} WHERE trx_hash = $1`, [pk]);
      console.log(`✓ Deleted from ${table}: ${pk}`);
    } catch (err) {
      console.error(`✗ Error deleting from ${table}:`, err.message);
    }
  }
}

async function main() {
  console.log('Connecting to PostgreSQL...');
  
  try {
    await client.connect();
    console.log('Connected to PostgreSQL successfully');
  } catch (err) {
    console.error('Failed to connect to PostgreSQL:', err);
    console.error('Connection details:', {
      host: client.host,
      port: client.port,
      database: client.database,
      user: client.user
    });
    process.exit(1);
  }
  
  let lineCount = 0;
  rl.on('line', async (line) => {
    lineCount++;
    
    if (line.includes('Reading SUBSTREAMS_API_TOKEN')) {
      console.log('Skipping API token line');
      return;
    }
    
    try {
      const data = JSON.parse(line);
      
      if (data['@data'] && data['@data'].tableChanges) {
        console.log(`Processing block ${data['@block']} with ${data['@data'].tableChanges.length} changes`);
        for (const change of data['@data'].tableChanges) {
          await processTableChange(change);
        }
      }
    } catch (err) {
      console.error(`Error processing line ${lineCount}:`, err.message);
      if (err instanceof SyntaxError) {
        console.error('Invalid JSON:', line.substring(0, 100) + '...');
      }
    }
  });
  
  rl.on('close', async () => {
    await client.end();
    console.log('Disconnected from PostgreSQL');
  });
}

main().catch(err => {
  console.error('Fatal error:', err);
  process.exit(1);
});