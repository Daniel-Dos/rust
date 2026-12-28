import type {ReactNode} from 'react';
import Layout from '@theme/Layout';
import CourseShowcase from '@site/src/components/CourseShowcase';
import HomepageFeatures from '@site/src/components/HomepageFeatures';

export default function Home(): ReactNode {
  return (
    <Layout
      title="Curso gratuito de Rust em português"
      description="Curso gratuito de Rust em português, do básico ao avançado: trilhas básica, intermediária e avançada, com código aberto, certificados e exercícios práticos.">
      <main>
        <CourseShowcase />
        <HomepageFeatures />
      </main>
    </Layout>
  );
}
