import { invoke } from '@tauri-apps/api/core';
import { useState } from 'react';
import { GenerateProofRequest, GenerateProofResponse, VerifyProofRequest, VerifyProofResponse } from './zkp';

function uint8ArrayToBase64(bytes: Uint8Array): string {
  let binary = '';
  const len = bytes.byteLength;
  for (let i = 0; i < len; i++) {
    binary += String.fromCharCode(bytes[i]);
  }
  return window.btoa(binary);
}

function base64ToUint8Array(base64: string): Uint8Array {
  const binary_string = window.atob(base64);
  const len = binary_string.length;
  const bytes = new Uint8Array(len);
  for (let i = 0; i < len; i++) {
    bytes[i] = binary_string.charCodeAt(i);
  }
  return bytes;
}

export default function ZkpComponent() {
  const [secret, setSecret] = useState<number | null>(null);
  const [proof, setProof] = useState<number[] | null>(null);
  const [publicInputs, setPublicInputs] = useState<number[] | null>(null);
  const [verificationResult, setVerificationResult] = useState<boolean | null>(null);
  const [status, setStatus] = useState<string>('');

  const generateSecret = () => {
    const newSecret = Math.floor(Math.random() * 1000);
    setSecret(newSecret);
    setProof(null);
    setPublicInputs(null);
    setVerificationResult(null);
    setStatus(`Generated secret: ${newSecret}`);
  };

  const generateProof = async () => {
    if (secret === null) {
      setStatus('Please generate a secret first.');
      return;
    }
    setStatus('Generating proof... (this may take a moment)');
    try {
      const request = GenerateProofRequest.create({ secret });
      const requestBytes = GenerateProofRequest.encode(request).finish();
      const requestBase64 = uint8ArrayToBase64(requestBytes);

      const responseBase64 = await invoke<string>('prove', { request: requestBase64 });
      const responseBytes = base64ToUint8Array(responseBase64);
      const response = GenerateProofResponse.decode(responseBytes);

      setProof(Array.from(response.proof));
      setPublicInputs(Array.from(response.publicInputs));
      setStatus('Proof generated successfully!');
    } catch (error) {
      console.error(error);
      setStatus('Error generating proof: ' + error);
    }
  };

  const verifyProof = async () => {
    if (!proof || !publicInputs) {
      setStatus('No proof to verify.');
      return;
    }
    setStatus('Verifying proof...');
    try {
      const request = VerifyProofRequest.create({
        proof: new Uint8Array(proof),
        publicInputs: new Uint8Array(publicInputs)
      });
      const requestBytes = VerifyProofRequest.encode(request).finish();
      const requestBase64 = uint8ArrayToBase64(requestBytes);

      const responseBase64 = await invoke<string>('verify', { request: requestBase64 });
      const responseBytes = base64ToUint8Array(responseBase64);
      const response = VerifyProofResponse.decode(responseBytes);

      setVerificationResult(response.isValid);
      setStatus(response.isValid ? 'Proof Verified: VALID ✅' : 'Proof Verified: INVALID ❌');
    } catch (error) {
      console.error(error);
      setStatus('Error verifying proof: ' + error);
    }
  };

  return (
    <div className="zkp-container">
      <div className="card">
        <h2>1. Generate Secret</h2>
        <p className="mb-2">Create a secure random secret to prove knowledge of.</p>
        <button onClick={generateSecret} className="primary">
          Generate New Secret
        </button>
        <div className="mt-4 text-center">
          {secret !== null ? (
            <span style={{ fontFamily: 'monospace', fontSize: '1.2em', color: 'var(--accent-primary)' }}>
              Secret: {secret}
            </span>
          ) : (
            <span style={{ color: 'var(--text-muted)' }}>No secret generated</span>
          )}
        </div>
      </div>

      <div className="card">
        <h2>2. Generate Proof</h2>
        <p className="mb-2">Construct a zero-knowledge proof using your secret.</p>
        <button onClick={generateProof} disabled={secret === null}>
          Generate Proof
        </button>
        <div className="mt-4 text-center">
          {proof ? (
            <span style={{ color: 'var(--success)' }}>✓ Proof Generated</span>
          ) : (
            <span style={{ color: 'var(--text-muted)' }}>Waiting for proof...</span>
          )}
        </div>
      </div>

      <div className="card">
        <h2>3. Verify Proof</h2>
        <p className="mb-2">Verify the validity of the proof without revealing the secret.</p>
        <button onClick={verifyProof} disabled={!proof}>
          Verify Proof
        </button>
        {verificationResult !== null && (
          <div className="mt-4 text-center">
            <p className={verificationResult ? 'success' : 'error'} style={{ fontSize: '1.2em' }}>
              {verificationResult ? 'VALID ✅' : 'INVALID ❌'}
            </p>
          </div>
        )}
      </div>

      <div className="status-bar">
        {status || 'Ready'}
      </div>
    </div>
  );
}
